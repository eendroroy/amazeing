use crate::cli::config::expand_config_args;
use crate::cli::{AmazeingArgs, ArgCommand};
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{CommandFactory, Parser};
use std::ffi::OsString;
use std::io::{BufRead, IsTerminal, Write, stdin, stdout};

const SUBCOMMANDS: [(&str, &str); 3] =
    [("create", "Create a Maze"), ("view", "View a Maze"), ("solve", "Solve a Maze")];

/// Parses the process arguments, asking on the terminal for any mandatory value that was omitted.
/// Falls back to the regular clap error when stdin is not a terminal.
pub(crate) fn parse_or_prompt() -> AmazeingArgs {
    let argv: Vec<OsString> = std::env::args_os().collect();
    let interactive = stdin().is_terminal() && stdout().is_terminal();
    match parse_with_prompts(argv, interactive, &mut stdin().lock(), &mut stdout()) {
        Ok(args) => args,
        Err(error) => error.exit(),
    }
}

pub(crate) fn parse_with_prompts(
    argv: Vec<OsString>,
    interactive: bool,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<AmazeingArgs, clap::Error> {
    let mut argv = expand_config_args(argv)?;
    // Length of `argv` before the most recent answer, so a rejected answer can be asked again.
    let mut checkpoint: Option<usize> = None;
    loop {
        let error = match AmazeingArgs::try_parse_from(&argv) {
            Ok(args) => match missing_output(&args) {
                Some(flag) if interactive => {
                    checkpoint = Some(argv.len());
                    ask_and_push(&mut argv, flag, input, out)?;
                    continue;
                }
                _ => return Ok(args),
            },
            Err(error) => error,
        };
        if !interactive {
            return Err(error);
        }
        match error.kind() {
            ErrorKind::MissingSubcommand | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
                let Some(name) = ask_subcommand(input, out) else { return Err(error) };
                argv.push(name.into());
            }
            ErrorKind::MissingRequiredArgument => {
                let flags = missing_flags(&error);
                if flags.is_empty() {
                    return Err(error);
                }
                for flag in flags {
                    checkpoint = Some(argv.len());
                    ask_and_push(&mut argv, &flag, input, out)?;
                }
            }
            ErrorKind::ValueValidation | ErrorKind::InvalidValue | ErrorKind::UnknownArgument => {
                let Some(length) = checkpoint.take() else { return Err(error) };
                let _ = writeln!(out, "{}", error.to_string().lines().next().unwrap_or_default());
                argv.truncate(length);
            }
            _ => return Err(error),
        }
    }
}

/// `create` needs somewhere to write the maze unless a simulation is shown.
fn missing_output(args: &AmazeingArgs) -> Option<&'static str> {
    match &args.command {
        ArgCommand::Create(create) if create.maze.is_none() && !create.verbose => Some("--maze"),
        _ => None,
    }
}

fn missing_flags(error: &clap::Error) -> Vec<String> {
    match error.get(ContextKind::InvalidArg) {
        Some(ContextValue::Strings(items)) => items
            .iter()
            .filter_map(|item| item.split_whitespace().find(|part| part.starts_with("--")).map(str::to_owned))
            .collect(),
        Some(ContextValue::String(item)) => item
            .split_whitespace()
            .find(|part| part.starts_with("--"))
            .map(str::to_owned)
            .into_iter()
            .collect(),
        _ => vec![],
    }
}

fn describe(argv: &[OsString], flag: &str) -> String {
    let command = AmazeingArgs::command();
    let chosen = argv.iter().find_map(|a| {
        let a = a.to_string_lossy();
        command
            .get_subcommands()
            .find(|s| s.get_name() == a || s.get_all_aliases().any(|alias| alias == a))
    });
    let long = flag.trim_start_matches("--");
    chosen
        .into_iter()
        .flat_map(|s| s.get_arguments())
        .find(|a| a.get_long() == Some(long))
        .and_then(|a| a.get_help().map(|h| h.to_string()))
        .map(|h| h.lines().next().unwrap_or_default().to_owned())
        .unwrap_or_else(|| flag.to_owned())
}

fn read_line(input: &mut dyn BufRead) -> Option<String> {
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_owned()),
    }
}

fn ask_subcommand(input: &mut dyn BufRead, out: &mut dyn Write) -> Option<&'static str> {
    loop {
        let _ = writeln!(out, "No command given. Choose one:");
        for (i, (name, help)) in SUBCOMMANDS.iter().enumerate() {
            let _ = writeln!(out, "  {}) {name} - {help}", i + 1);
        }
        let _ = write!(out, "Command [1-{}]: ", SUBCOMMANDS.len());
        let _ = out.flush();
        let answer = read_line(input)?;
        let picked = answer
            .parse::<usize>()
            .ok()
            .and_then(|n| SUBCOMMANDS.get(n.checked_sub(1)?))
            .or_else(|| SUBCOMMANDS.iter().find(|(name, _)| name.eq_ignore_ascii_case(&answer)));
        if let Some((name, _)) = picked {
            return Some(name);
        }
    }
}

fn ask_and_push(
    argv: &mut Vec<OsString>,
    flag: &str,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<(), clap::Error> {
    let label = describe(argv, flag);
    loop {
        let _ = write!(out, "{label} ({flag}): ");
        let _ = out.flush();
        match read_line(input) {
            Some(value) if !value.is_empty() => {
                argv.push(flag.into());
                argv.push(value.into());
                return Ok(());
            }
            Some(_) => continue,
            None => {
                return Err(clap::Error::raw(
                    ErrorKind::MissingRequiredArgument,
                    format!("missing required argument {flag}\n"),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str], answers: &str, interactive: bool) -> (Result<AmazeingArgs, clap::Error>, String) {
        let argv = args.iter().map(OsString::from).collect();
        let mut out = vec![];
        let result = parse_with_prompts(argv, interactive, &mut answers.as_bytes(), &mut out);
        (result, String::from_utf8(out).unwrap())
    }

    #[test]
    fn complete_arguments_are_not_prompted() {
        let (result, out) = run(&["amazeing", "create", "-r", "5", "-c", "5", "-m", "x.maze"], "", true);
        assert!(result.is_ok());
        assert!(out.is_empty());
    }

    #[test]
    fn missing_rows_and_cols_are_asked() {
        let (result, out) = run(
            &["amazeing", "create", "-m", "x.maze"],
            "7
9
",
            true,
        );
        match result.unwrap().command {
            ArgCommand::Create(create) => assert_eq!((create.rows, create.cols), (7, 9)),
            other => panic!("{other:?}"),
        }
        assert!(out.contains("--rows") && out.contains("--cols"));
    }

    #[test]
    fn invalid_answers_are_asked_again() {
        let (result, _) = run(
            &["amazeing", "create", "-m", "x.maze", "-c", "4"],
            "abc
6
",
            true,
        );
        match result.unwrap().command {
            ArgCommand::Create(create) => assert_eq!((create.rows, create.cols), (6, 4)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn missing_subcommand_and_maze_are_asked() {
        let (result, _) = run(
            &["amazeing"],
            "2
some.maze
",
            true,
        );
        match result.unwrap().command {
            ArgCommand::View(view) => assert_eq!(view.maze.to_str(), Some("some.maze")),
            other => panic!("{other:?}"),
        }
        let (result, _) = run(
            &["amazeing", "create", "-r", "3", "-c", "3"],
            "out.maze
",
            true,
        );
        match result.unwrap().command {
            ArgCommand::Create(create) => assert_eq!(create.maze.unwrap().to_str(), Some("out.maze")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn non_interactive_and_eof_keep_clap_errors() {
        assert!(
            run(
                &["amazeing", "solve"],
                "x.maze
",
                false
            )
            .0
            .is_err()
        );
        assert!(run(&["amazeing", "solve"], "", true).0.is_err());
    }
}
