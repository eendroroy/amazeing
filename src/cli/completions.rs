//! Keeps the committed shell completions in step with the command-line definition.
//! Regenerate them with `UPDATE_COMPLETIONS=1 cargo test --lib shell_completions_are_up_to_date`.

use crate::cli::AmazeingArgs;
use clap::CommandFactory;
use clap_complete::{Generator, Shell, generate};
use std::path::Path;

#[test]
fn shell_completions_are_up_to_date() {
    let name = env!("CARGO_PKG_NAME");
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("contrib/completions");
    let update = std::env::var_os("UPDATE_COMPLETIONS").is_some();

    for shell in [Shell::Bash, Shell::Elvish, Shell::Fish, Shell::PowerShell, Shell::Zsh] {
        let mut expected = Vec::new();
        generate(shell, &mut AmazeingArgs::command(), name, &mut expected);
        let path = directory.join(shell.file_name(name));
        if update {
            std::fs::write(&path, expected).unwrap();
        } else {
            assert!(
                std::fs::read(&path).is_ok_and(|actual| actual == expected),
                "{} is out of date; run `UPDATE_COMPLETIONS=1 cargo test --lib shell_completions_are_up_to_date`",
                path.display()
            );
        }
    }
}
