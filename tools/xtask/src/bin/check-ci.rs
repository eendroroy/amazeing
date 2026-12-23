//! Runs the checks of .github/workflows/ci.yml locally (CI runs only when started by hand).
//!
//! Usage: `cargo check-ci [--fast]`. `--fast` skips the test suite, the docs check and the benchmark run.
//!
//! Every step runs even after one fails; the failed ones are named at the end, and the exit code is 1.

use std::path::PathBuf;
use std::process::{Command, ExitCode};
use xtask::{cargo, tool};

fn main() -> ExitCode {
    let mut fast = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--fast" => fast = true,
            "-h" | "--help" => {
                println!("Runs the checks of .github/workflows/ci.yml locally.");
                println!(
                    "Usage: cargo check-ci [--fast]   --fast skips the test suite, the docs check and the benchmark run."
                );
                return ExitCode::SUCCESS;
            }
            _ => {
                eprintln!("unknown option: {arg}");
                return ExitCode::from(2);
            }
        }
    }
    // The xtask package sits in tools/xtask/ of the repository.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

    warn_about_toolchain();

    let mut steps: Vec<(&str, &[&str])> = vec![
        ("fmt", &["fmt", "--check"]),
        ("clippy (native)", &["clippy", "--all-targets", "--", "-D", "warnings"]),
        ("clippy (wasm32)", &["clippy", "--target", "wasm32-unknown-unknown", "--", "-D", "warnings"]),
    ];
    if !fast {
        steps.push(("test", &["test"]));
        steps.push(("docs", &["check-docs"]));
        steps.push(("bench (test mode)", &["bench", "--bench", "benchmarks", "--", "--test"]));
    }

    let mut failed = Vec::new();
    for (name, args) in steps {
        println!("\n==> {name}");
        if !passes(Command::new(cargo()).args(args).current_dir(&root)) {
            failed.push(name);
        }
    }
    println!("\n==> deny");
    let denied = match tool("cargo-deny") {
        Ok(mut deny) => !passes(deny.arg("check").current_dir(&root)),
        Err(error) => {
            eprintln!("error: {error}");
            true
        }
    };
    if denied {
        failed.push("deny");
    }

    println!();
    if failed.is_empty() {
        println!("all checks passed");
        ExitCode::SUCCESS
    } else {
        println!("failed: {}", failed.join(" "));
        ExitCode::FAILURE
    }
}

fn passes(command: &mut Command) -> bool {
    command.status().is_ok_and(|status| status.success())
}

/// The output of a command, or None when it cannot run. A failing exit is fine: `rustup check` exits non-zero
/// when an update is available, and an empty or odd output reads as unknown anyway.
fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// CI installs the latest stable; an older local clippy can miss new lints, and the browser build needs its
/// target. Clippy reports 0.1.N for Rust 1.N; `rustup check` names the newest stable (needs the network).
fn warn_about_toolchain() {
    let local = output(&cargo(), &["clippy", "--version"])
        .and_then(|v| v.split_whitespace().nth(1)?.split('.').nth(2)?.parse::<u32>().ok());
    let stable = output("rustup", &["check"]).and_then(|text| {
        let line = text.lines().find(|line| line.starts_with("stable"))?;
        let version = line.split_whitespace().rfind(|w| w.split('.').count() == 3)?;
        version.split('.').nth(1)?.parse::<u32>().ok()
    });
    match (local, stable) {
        (None, _) => eprintln!("warning: clippy not found; run: rustup component add clippy"),
        (Some(local), None) => {
            eprintln!("warning: could not read the latest stable Rust (offline?); clippy is for Rust 1.{local}")
        }
        (Some(local), Some(stable)) if local < stable => {
            eprintln!("warning: clippy is for Rust 1.{local}, latest stable is 1.{stable}; run: rustup update stable")
        }
        _ => {}
    }
    let wasm = output("rustup", &["target", "list", "--installed"])
        .is_some_and(|text| text.lines().any(|line| line == "wasm32-unknown-unknown"));
    if !wasm {
        eprintln!("warning: wasm32-unknown-unknown missing; run: rustup target add wasm32-unknown-unknown");
    }
}
