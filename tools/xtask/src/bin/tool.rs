//! Runs one of the tools listed in this package's `Cargo.toml`, installing it first if it is missing.
//!
//! Usage: `tool NAME [ARGUMENTS...]`, through the aliases in `.cargo/config.toml`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(name) = args.next() else {
        eprintln!("usage: tool NAME [ARGUMENTS...]");
        return ExitCode::from(2);
    };
    let run = xtask::tool(&name.to_string_lossy())
        .and_then(|mut tool| tool.args(args).status().map_err(|error| error.to_string()));
    match run {
        Ok(status) => status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .map_or(ExitCode::FAILURE, ExitCode::from),
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
