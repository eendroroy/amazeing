//! Builds the list of sample mazes from `assets/maze`, and the list of languages from `assets/language`,
//! so that every maze and every language there is built into the program.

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
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/maze");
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
    languages();
}

/// Every `.toml` in `assets/language` is a language, named by its file, English first; every font in `assets/font`
/// is drawn with.
fn languages() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).to_path_buf();
    let (folder, font_folder) = (root.join("assets/language"), root.join("assets/font"));
    // The files in `folder` whose names end in one of `extensions`, sorted.
    let with = |folder: &Path, extensions: &[&str]| -> Vec<String> {
        println!("cargo:rerun-if-changed={}", folder.display());
        let mut files: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| folder.join(name).is_file())
            .filter(|name| extensions.iter().any(|ext| name.to_lowercase().ends_with(ext)))
            .collect();
        files.sort();
        files
    };
    let mut tables = with(&folder, &[".toml"]);
    tables.sort_by_key(|name| name != "English.toml");
    assert!(tables.first().is_some_and(|name| name == "English.toml"), "assets/language has no English.toml");
    let rows: String = tables
        .iter()
        .map(|name| format!("    ({:?}, include_str!({:?})),\n", &name[..name.len() - 5], folder.join(name)))
        .collect();
    let fonts = with(&font_folder, &[".ttf", ".otf"]);
    let font_rows: String = fonts
        .iter()
        .map(|name| format!("    ({name:?}, include_bytes!({:?})),\n", font_folder.join(name)))
        .collect();
    let code = format!(
        "const LANGUAGES: [(&str, &str); {}] = [\n{rows}];\nconst FONTS: [(&str, &[u8]); {}] = [\n{font_rows}];\n",
        tables.len(),
        fonts.len()
    );
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("languages.rs"), code).unwrap();
}
