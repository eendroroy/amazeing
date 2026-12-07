//! Builds the list of sample mazes from `assets/maze/included`, so every maze there is built into the program.

use std::path::Path;
use std::{env, fs};

/// Where a file's tier, the first word of its name, puts it in the list.
fn tier(name: &str) -> usize {
    ["demo-", "small-", "medium-", "large-"]
        .iter()
        .position(|tier| name.starts_with(tier))
        .unwrap_or(4)
}

fn main() {
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/maze/included");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut names: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".maze") && folder.join(name).is_file())
        .collect();
    names.sort_by(|a, b| (tier(a), a).cmp(&(tier(b), b)));
    let rows: String = names
        .iter()
        .map(|name| format!("    ({name:?}, include_str!({:?})),\n", folder.join(name)))
        .collect();
    let code = format!("const SAMPLES: [(&str, &str); {}] = [\n{rows}];\n", names.len());
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("samples.rs"), code).unwrap();
}
