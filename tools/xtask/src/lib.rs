//! The outside programs the tasks use. Each is installed the first time a task that needs it runs, never by a build
//! of the app. `[package.metadata.bin]` in this package's `Cargo.toml` lists them with their versions.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

#[derive(Deserialize)]
struct Manifest {
    package: Package,
}

#[derive(Deserialize)]
struct Package {
    metadata: Metadata,
}

#[derive(Deserialize)]
struct Metadata {
    bin: BTreeMap<String, Tool>,
}

#[derive(Deserialize)]
struct Tool {
    version: String,
}

/// The listed tools and the version of each to install.
fn listed() -> BTreeMap<String, String> {
    let manifest: Manifest = toml::from_str(include_str!("../Cargo.toml")).expect("the tools are listed in Cargo.toml");
    let tools = manifest.package.metadata.bin.into_iter();
    tools.map(|(name, tool)| (name, tool.version)).collect()
}

/// A command that runs the tool `name`, installed first if it is missing. One already installed is used as it is,
/// whatever its version. The error says why it cannot run.
pub fn tool(name: &str) -> Result<Command, String> {
    let tools = listed();
    let Some(version) = tools.get(name) else {
        let known: Vec<&str> = tools.keys().map(String::as_str).collect();
        return Err(format!("unknown tool: {name}; listed: {}", known.join(", ")));
    };
    let path = if let Some(path) = find(name) {
        path
    } else {
        install(name, version)?;
        find(name).ok_or_else(|| format!("{name} was installed, but not into PATH or cargo's bin folder"))?
    };
    let mut command = Command::new(path);
    // Cargo starts `cargo-deny` with `deny` as its first argument, and such programs expect it.
    if let Some(subcommand) = name.strip_prefix("cargo-") {
        command.arg(subcommand);
    }
    Ok(command)
}

/// The cargo that started this run, so everything uses the same toolchain.
pub fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".into())
}

fn install(name: &str, version: &str) -> Result<(), String> {
    eprintln!("{name} is not installed; installing {version}, once");
    let done = Command::new(cargo())
        .args(["install", "--locked", &format!("{name}@{version}")])
        .status()
        .is_ok_and(|status| status.success());
    if done {
        Ok(())
    } else {
        Err(format!("could not install {name} {version}"))
    }
}

/// Where the program is: on `PATH`, or where cargo installs programs.
fn find(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let on_path = std::env::var_os("PATH").map(|path| std::env::split_paths(&path).collect::<Vec<_>>());
    let cargo_home = std::env::var_os("CARGO_HOME").map(PathBuf::from);
    let cargo_home = cargo_home.or_else(|| std::env::home_dir().map(|home| home.join(".cargo")));
    let folders = on_path.into_iter().flatten().chain(cargo_home.map(|home| home.join("bin")));
    folders.map(|folder| folder.join(&file)).find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_tool_has_a_full_version() {
        let tools = listed();
        assert!(!tools.is_empty());
        for (name, version) in tools {
            assert_eq!(version.split('.').filter(|part| part.parse::<u32>().is_ok()).count(), 3, "{name} {version}");
        }
    }

    #[test]
    fn a_tool_not_listed_is_refused_not_installed() {
        assert!(tool("cargo-nothing").unwrap_err().contains("cargo-deny"));
    }
}
