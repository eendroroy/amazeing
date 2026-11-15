use clap::CommandFactory;
use clap::error::ErrorKind;
use std::ffi::OsString;
use std::path::PathBuf;
use toml::Value;

pub(crate) fn expand_config_args(argv: Vec<OsString>) -> Result<Vec<OsString>, clap::Error> {
    let mut config_path = None;
    let mut cli_args = Vec::with_capacity(argv.len());
    let mut arguments = argv.into_iter();
    if let Some(program) = arguments.next() {
        cli_args.push(program);
    }

    while let Some(argument) = arguments.next() {
        if argument == "--config" {
            let Some(path) = arguments.next() else {
                return Err(config_error("--config requires a file path"));
            };
            if config_path.replace(PathBuf::from(path)).is_some() {
                return Err(config_error("--config may only be specified once"));
            }
        } else if let Some(path) = argument.to_str().and_then(|arg| arg.strip_prefix("--config=")) {
            if path.is_empty() {
                return Err(config_error("--config requires a file path"));
            }
            if config_path.replace(PathBuf::from(path)).is_some() {
                return Err(config_error("--config may only be specified once"));
            }
        } else {
            cli_args.push(argument);
        }
    }

    let Some(config_path) = config_path else {
        return Ok(cli_args);
    };
    let contents = std::fs::read_to_string(&config_path)
        .map_err(|error| config_error(format!("could not read config file '{}': {error}", config_path.display())))?;
    let config: Value = toml::from_str(&contents)
        .map_err(|error| config_error(format!("could not parse config file '{}': {error}", config_path.display())))?;
    let (global_args, configured_command, command_args) = config_to_args(&config, &cli_args).map_err(config_error)?;

    if let Some((index, cli_command)) = find_cli_command(&cli_args) {
        if cli_command != configured_command {
            return Err(config_error(format!(
                "config command '{configured_command}' conflicts with command-line command '{cli_command}'"
            )));
        }
        cli_args.remove(index);
    }

    let mut result = Vec::with_capacity(cli_args.len() + global_args.len() + command_args.len() + 1);
    result.push(cli_args.remove(0));
    result.push("--config".into());
    result.push(config_path.into_os_string());
    result.extend(global_args);
    result.push(configured_command.into());
    result.extend(command_args);
    result.extend(cli_args);
    Ok(result)
}

fn find_cli_command(args: &[OsString]) -> Option<(usize, &'static str)> {
    let mut index = 1;
    while let Some(argument) = args.get(index) {
        let value = argument.to_string_lossy();
        if matches!(value.as_ref(), "--zoom" | "-Z" | "--colors" | "-C") {
            index += 2;
            continue;
        }
        if value.starts_with("--zoom=")
            || value.starts_with("--colors=")
            || value.starts_with("-Z") && value.len() > 2
            || value.starts_with("-C") && value.len() > 2
            || value.starts_with('-')
        {
            index += 1;
            continue;
        }
        if let Some(command) = command_name(argument) {
            return Some((index, command));
        }
        index += 1;
    }
    None
}

fn config_to_args(config: &Value, cli_args: &[OsString]) -> Result<(Vec<OsString>, String, Vec<OsString>), String> {
    let root = config
        .as_table()
        .ok_or_else(|| "config file must contain a TOML table".to_owned())?;
    let command = root
        .get("command")
        .and_then(Value::as_str)
        .ok_or_else(|| "config file must specify command = \"create\", \"view\", or \"solve\"".to_owned())?;
    if !matches!(command, "create" | "view" | "solve") {
        return Err(format!("unsupported config command '{command}'"));
    }

    let mut global_args = Vec::new();
    for (key, value) in root {
        if matches!(key.as_str(), "command" | "create" | "view" | "solve") {
            continue;
        }
        if option_was_provided(cli_args, key, command) {
            continue;
        }
        append_option(&mut global_args, key, value)?;
    }

    let mut command_args = Vec::new();
    for other in ["create", "view", "solve"] {
        if let Some(value) = root.get(other) {
            if other != command {
                return Err(format!("config section '[{other}]' does not match command '{command}'"));
            }
            let options = value
                .as_table()
                .ok_or_else(|| format!("config section '[{other}]' must be a table"))?;
            for (key, value) in options {
                if key == "fps"
                    && matches!(other, "create" | "solve")
                    && options.get("verbose") == Some(&Value::Boolean(false))
                    && !cli_verbose_provided(cli_args, command)
                {
                    continue;
                }
                if key == "verbose" && cli_verbose_provided(cli_args, command)
                    || option_was_provided(cli_args, key, command)
                {
                    continue;
                }
                append_option(&mut command_args, key, value)?;
            }
        }
    }

    Ok((global_args, command.to_owned(), command_args))
}

fn cli_verbose_provided(cli_args: &[OsString], command: &str) -> bool {
    let definition = crate::cli::AmazeingArgs::command();
    let subcommand = definition.find_subcommand(command).expect("known command");
    let find_long = |name: &str| {
        definition
            .get_arguments()
            .chain(subcommand.get_arguments())
            .find(|arg| arg.get_long() == Some(name))
    };
    let find_short = |name: char| {
        definition
            .get_arguments()
            .chain(subcommand.get_arguments())
            .find(|arg| arg.get_short() == Some(name))
    };
    let mut args = cli_args.iter().skip(1);
    while let Some(argument) = args.next() {
        let Some(argument) = argument.to_str() else { continue };
        if argument == "--" {
            break;
        }
        if let Some(long) = argument.strip_prefix("--") {
            let (name, value) = long.split_once('=').map_or((long, None), |(name, value)| (name, Some(value)));
            if name == "verbose" {
                return true;
            }
            if value.is_none() && find_long(name).is_some_and(|arg| arg.get_action().takes_values()) {
                args.next();
            }
        } else if let Some(shorts) = argument.strip_prefix('-') {
            let mut chars = shorts.chars().peekable();
            while let Some(short) = chars.next() {
                if short == 'v' {
                    return true;
                }
                if find_short(short).is_some_and(|arg| arg.get_action().takes_values()) {
                    if chars.peek().is_none() {
                        args.next();
                    }
                    break;
                }
            }
        }
    }
    false
}

fn option_was_provided(cli_args: &[OsString], key: &str, command: &str) -> bool {
    let long = key.replace('_', "-");
    let command_definition = crate::cli::AmazeingArgs::command();
    let command_options = command_definition
        .get_subcommands()
        .find(|subcommand| subcommand.get_name() == command)
        .into_iter()
        .flat_map(|subcommand| subcommand.get_arguments());
    let option = command_definition
        .get_arguments()
        .chain(command_options)
        .find(|option| option.get_long() == Some(long.as_str()));
    let short = option.and_then(|option| option.get_short());

    cli_args.iter().any(|argument| {
        let Some(argument) = argument.to_str() else {
            return false;
        };
        argument == format!("--{long}")
            || argument.starts_with(&format!("--{long}="))
            || short.is_some_and(|short| {
                argument
                    .strip_prefix('-')
                    .is_some_and(|value| !value.starts_with('-') && value.starts_with(short))
            })
    })
}

fn append_option(args: &mut Vec<OsString>, key: &str, value: &Value) -> Result<(), String> {
    let option = format!("--{}", key.replace('_', "-"));
    match value {
        Value::Boolean(false) => {}
        Value::Boolean(true) => args.push(option.into()),
        Value::Array(values) => {
            for value in values {
                append_value(args, &option, value)?;
            }
        }
        value => append_value(args, &option, value)?,
    }
    Ok(())
}

fn append_value(args: &mut Vec<OsString>, option: &str, value: &Value) -> Result<(), String> {
    let value = match value {
        Value::String(value) => value.clone(),
        Value::Integer(value) => value.to_string(),
        Value::Float(value) => value.to_string(),
        Value::Boolean(value) => value.to_string(),
        _ => return Err(format!("config option '{option}' must have a scalar value")),
    };
    args.push(option.into());
    args.push(value.into());
    Ok(())
}

fn command_name(argument: &OsString) -> Option<&'static str> {
    match argument.to_str()? {
        "create" | "C" => Some("create"),
        "view" | "V" => Some("view"),
        "solve" | "S" => Some("solve"),
        _ => None,
    }
}

fn config_error(message: impl Into<String>) -> clap::Error {
    clap::Error::raw(ErrorKind::ValueValidation, message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{AmazeingArgs, ArgCommand, ArgEffect, ArgProcedure};
    use clap::Parser;

    #[test]
    fn config_fps_is_ignored_when_verbose_is_false() {
        for (command, required) in [("create", "rows = 5\ncols = 5\nmaze = 'out.maze'"), ("solve", "maze = 'in.maze'")]
        {
            for verbose in [false, true] {
                let config = format!("command = '{command}'\n[{command}]\n{required}\nverbose = {verbose}\nfps = 95.0");
                let path = temporary_config(&config);
                for cli_verbose in [None, Some("--verbose"), Some("-v"), Some("-Pv")] {
                    let mut argv = vec![OsString::from("amazeing"), OsString::from("--config"), path.clone().into()];
                    if let Some(flag) = cli_verbose {
                        argv.push(flag.into());
                    }
                    let parsed = AmazeingArgs::try_parse_from(expand_config_args(argv).unwrap()).unwrap();
                    let expected_verbose = verbose || cli_verbose.is_some();
                    let expected_fps = if expected_verbose { 95.0 } else { 60.0 };
                    match parsed.command {
                        ArgCommand::Create(args) => {
                            assert_eq!((args.verbose, args.fps), (expected_verbose, expected_fps));
                        }
                        ArgCommand::Solve(args) => {
                            assert_eq!((args.verbose, args.fps), (expected_verbose, expected_fps));
                        }
                        _ => panic!("unexpected command"),
                    }
                }
                std::fs::remove_file(path).unwrap();
            }
        }
    }

    #[test]
    fn cli_fps_without_verbose_is_still_rejected() {
        let path = temporary_config("command = 'solve'\n[solve]\nmaze = 'in.maze'\nverbose = false\nfps = 95.0");
        let argv = ["amazeing", "--config", path.to_str().unwrap(), "--fps", "30"]
            .into_iter()
            .map(OsString::from)
            .collect();
        let error = AmazeingArgs::try_parse_from(expand_config_args(argv).unwrap()).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn verbose_flag_detection_skips_option_values() {
        for args in [
            vec!["amazeing", "--maze", "-v"],
            vec!["amazeing", "-m", "-v"],
            vec!["amazeing", "-mverbose"],
            vec!["amazeing", "--", "-v"],
        ] {
            let args = args.into_iter().map(OsString::from).collect::<Vec<_>>();
            assert!(!cli_verbose_provided(&args, "solve"), "{args:?}");
        }
    }

    #[test]
    fn solve_endpoints_from_config_can_be_overridden() {
        let config_path = temporary_config(
            r#"
command = "solve"
[solve]
maze = "example.maze"
start = "1,2"
end = "3,4"
"#,
        );
        let args = ["amazeing", "--config", config_path.to_str().unwrap(), "--start", "5,6"]
            .into_iter()
            .map(OsString::from)
            .collect();
        let parsed = AmazeingArgs::try_parse_from(expand_config_args(args).unwrap()).unwrap();
        std::fs::remove_file(config_path).unwrap();
        let ArgCommand::Solve(solve) = parsed.command else {
            panic!("expected solve command");
        };
        assert_eq!(solve.start, Some("5,6".parse().unwrap()));
        assert_eq!(solve.end, Some("3,4".parse().unwrap()));
    }

    #[test]
    fn config_values_are_parsed_and_cli_options_override_them() {
        let config_path = temporary_config(
            r#"
command = "create"
zoom = 1.5

[create]
rows = 9
cols = 11
verbose = true
effect = ["torch", "glow"]
"#,
        );
        let expanded = expand_config_args(
            ["amazeing", "--config", config_path.to_str().unwrap(), "create", "--rows", "13"]
                .into_iter()
                .map(OsString::from)
                .collect(),
        )
        .expect("config file should expand");
        let parsed = AmazeingArgs::try_parse_from(expanded).expect("config and command-line args should parse");
        assert_eq!(parsed.config.as_deref(), Some(config_path.as_path()));
        let _ = std::fs::remove_file(config_path);

        assert_eq!(parsed.zoom, 1.5);
        match parsed.command {
            ArgCommand::Create(create) => {
                assert_eq!((create.rows, create.cols), (13, 11));
                assert_eq!(create.procedure, ArgProcedure::Dfs);
                assert!(create.verbose);
                assert_eq!(create.effect, [ArgEffect::Torch, ArgEffect::Glow]);
            }
            other => panic!("expected create command, got {other:?}"),
        }
    }

    #[test]
    fn config_sections_must_match_the_selected_command() {
        let error = config_to_args(
            &toml::from_str(
                r#"
command = "solve"

[create]
rows = 5
"#,
            )
            .unwrap(),
            &[],
        )
        .unwrap_err();
        assert!(error.contains("does not match command"));
    }

    fn temporary_config(contents: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "amazeing-config-{}-{}.toml",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        std::fs::write(&path, contents).expect("write config file");
        path
    }
}
