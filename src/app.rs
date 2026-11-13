mod common;
mod create;
mod solve;
mod view;

use crate::cli::ArgCommand::{Create, Solve, View};
use crate::cli::{ArgCommand, ArgProcedure};

pub async fn run() {
    let amazeing_args = crate::cli::parse_or_prompt();

    if let Err(error) = validate_procedure(&amazeing_args.command) {
        error.exit();
    }

    match amazeing_args.command.clone() {
        Create(args) => create::run(&amazeing_args, args).await,
        View(args) => view::run(&amazeing_args, args).await,
        Solve(args) => solve::run(&amazeing_args, args).await,
    }
}

fn validate_procedure(command: &ArgCommand) -> Result<(), clap::Error> {
    let unsupported = match command {
        Create(args)
            if matches!(
                args.procedure,
                ArgProcedure::GreedyBestFirst | ArgProcedure::DeadEndFilling | ArgProcedure::WallFollower
            ) =>
        {
            Some(format!("{} is not available for maze generation", args.procedure))
        }
        Solve(args)
            if matches!(
                args.procedure,
                ArgProcedure::Prim | ArgProcedure::Kruskal | ArgProcedure::GrowingTree | ArgProcedure::HuntAndKill
            ) =>
        {
            Some(format!("{} is not available for maze solving", args.procedure))
        }
        _ => None,
    };
    match unsupported {
        Some(message) => Err(clap::Error::raw(clap::error::ErrorKind::InvalidValue, message)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::AmazeingArgs;
    use clap::Parser;

    #[test]
    fn unsupported_mode_combinations_are_rejected() {
        for (arguments, expected) in [
            (
                vec!["amazeing", "create", "--rows", "5", "--cols", "5", "--procedure", "greedy-best-first"],
                "not available for maze generation",
            ),
            (
                vec!["amazeing", "create", "--rows", "5", "--cols", "5", "--procedure", "wall-follower"],
                "not available for maze generation",
            ),
            (vec!["amazeing", "solve", "--maze", "maze.maze", "--procedure", "prim"], "not available for maze solving"),
            (
                vec!["amazeing", "solve", "--maze", "maze.maze", "--procedure", "kruskal"],
                "not available for maze solving",
            ),
            (vec!["amazeing", "solve", "--maze", "maze.maze", "--procedure", "hk"], "not available for maze solving"),
        ] {
            let args = AmazeingArgs::try_parse_from(arguments).unwrap();
            let error = validate_procedure(&args.command).unwrap_err();
            assert_eq!(error.kind(), clap::error::ErrorKind::InvalidValue);
            assert!(error.to_string().contains(expected));
        }
        let args = AmazeingArgs::try_parse_from(["amazeing", "create", "--rows", "5", "--cols", "5"]).unwrap();
        assert!(validate_procedure(&args.command).is_ok());
    }
}
