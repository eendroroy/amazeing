//! Checks the docs against the app, and that their links, images and anchors lead somewhere.
//!
//! Usage: `cargo check-docs`. Every check runs even after one fails; each problem is printed, and the exit code is 1.

use amazeing::doc_facts::{self, Algorithm};
use amazeing::maze::{ShapeFamily, UnitShape};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    // The xtask package sits in tools/xtask/ of the repository.
    std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).expect("the repository is there");
    let checks = [
        ("links", links()),
        ("algorithms", algorithms()),
        ("shapes", shapes()),
        ("README counts", readme_counts()),
        ("theme pictures", theme_pictures()),
    ];
    let mut passed = true;
    for (name, problems) in checks {
        println!("{name}: {}", if problems.is_empty() { "ok" } else { "FAILED" });
        for problem in &problems {
            println!("  {problem}");
        }
        passed &= problems.is_empty();
    }
    if passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn pages(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            pages(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            files.push(path);
        }
    }
}

// Ignore examples of Markdown inside fenced code blocks.
fn prose(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut fenced = false;
    text.lines().enumerate().filter(move |(_, line)| {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            return false;
        }
        !fenced
    })
}

fn anchors(text: &str) -> HashSet<String> {
    let mut ids = HashSet::new();
    for (_, line) in prose(text) {
        if let Some(title) = line.strip_prefix('#') {
            let slug = title
                .trim_start_matches('#')
                .trim()
                .to_lowercase()
                .replace(|c: char| !c.is_alphanumeric() && !" -_".contains(c), "")
                .replace(' ', "-");
            let mut id = slug.clone();
            let mut suffix = 0;
            while !ids.insert(id) {
                suffix += 1;
                id = format!("{slug}-{suffix}");
            }
        }
        for tag in line.split("<a id=\"").skip(1) {
            if let Some((id, _)) = tag.split_once('"') {
                ids.insert(id.to_owned());
            }
        }
    }
    ids
}

/// Local links whose file or heading is missing.
fn links() -> Vec<String> {
    let mut files = vec![PathBuf::from("README.md"), PathBuf::from("CONTRIBUTING.md"), PathBuf::from("CHANGELOG.md")];
    pages(Path::new("docs"), &mut files);
    let mut index = HashMap::new();
    let mut broken = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        for (number, line) in prose(&text) {
            for link in line.split("](").skip(1) {
                let Some((url, _)) = link.split_once(')') else { continue };
                if url.contains("://") || url.starts_with("mailto:") {
                    continue;
                }
                let (path, fragment) = url.split_once('#').unwrap_or((url, ""));
                let target = if path.is_empty() {
                    file.clone()
                } else {
                    file.parent().unwrap().join(path)
                };
                let valid = target.exists()
                    && (fragment.is_empty()
                        || index
                            .entry(target.canonicalize().unwrap())
                            .or_insert_with(|| anchors(&fs::read_to_string(&target).unwrap()))
                            .contains(fragment));
                if !valid {
                    broken.push(format!("{}:{} {url}", file.display(), number + 1));
                }
            }
        }
    }
    broken
}

/// The algorithm tables, and the shapes each heuristic is safe on.
fn algorithms() -> Vec<String> {
    let text = read("docs/reference/algorithms.md");
    let mut problems = table(&text, "Generators", false, &doc_facts::generators());
    problems.extend(table(&text, "Solvers", true, &doc_facts::solvers()));
    for (name, safe) in doc_facts::heuristics() {
        let start = format!("| `{name}`");
        let Some(line) = text.lines().find(|line| line.starts_with(&start)) else {
            problems.push(format!("no row for heuristic `{name}`"));
            continue;
        };
        let expected = if safe.len() == UnitShape::ALL.len() {
            "Every shape".to_owned()
        } else {
            code(&safe)
        };
        expect(&mut problems, &name, cell(line, 3), &expected);
    }
    problems
}

/// What is wrong with the table under `heading`: one row for each of `listed`, saying what the app says, and no more.
fn table(text: &str, heading: &str, solver: bool, listed: &[Algorithm]) -> Vec<String> {
    let mut problems = Vec::new();
    let section = text.split_once(&format!("## {heading}\n")).map_or("", |(_, section)| section);
    let rows = section
        .trim_start()
        .lines()
        .take_while(|line| line.starts_with('|'))
        .skip(2)
        .count();
    if rows != listed.len() {
        problems.push(format!("{heading}: {rows} rows for {}", listed.len()));
    }
    for algorithm in listed {
        let name = &algorithm.name;
        // A row links to the algorithm's section; a solver's may share its name with a generator's.
        let start = format!("| [`{name}`](#");
        let named = |line: &&str| {
            line.strip_prefix(&start)
                .is_some_and(|rest| rest.starts_with("solver-") == solver)
        };
        let named: Vec<&str> = text.lines().filter(named).collect();
        let [line] = named[..] else {
            problems.push(format!("{heading}: {} rows for `{name}`", named.len()));
            continue;
        };
        expect(&mut problems, name, cell(line, 1), &code(&algorithm.aliases));
        expect(&mut problems, name, cell(line, 2), algorithm.about);
        for &(phrase, wanted) in &algorithm.limits {
            if cell(line, 3).contains(phrase) != wanted {
                let should = if wanted { "should" } else { "should not" };
                problems.push(format!("`{name}`: Limits {should} say \"{phrase}\""));
            }
        }
        if solver && (cell(line, 4) == "Yes") != algorithm.heuristic {
            problems.push(format!("`{name}`: wrong about using a heuristic"));
        }
    }
    problems
}

/// Cell `index` of a table row, empty if it has none.
fn cell(row: &str, index: usize) -> &str {
    row.trim_matches('|').split(" | ").nth(index).unwrap_or_default().trim()
}

/// `names` as the docs list them: each as code, with commas between.
fn code(names: &[impl ToString]) -> String {
    let names: Vec<String> = names.iter().map(|name| format!("`{}`", name.to_string())).collect();
    names.join(", ")
}

fn expect(problems: &mut Vec<String>, name: &str, found: &str, expected: &str) {
    if found != expected {
        problems.push(format!("`{name}`: says \"{found}\", should say \"{expected}\""));
    }
}

/// The illustrated reference lists each family's shapes in catalog order.
fn shapes() -> Vec<String> {
    let text = read("docs/reference/shapes.md");
    let mut problems = Vec::new();
    for family in ShapeFamily::ALL {
        let heading = format!("### {}", family.heading());
        let listed: Vec<&str> = text
            .lines()
            .skip_while(|line| *line != heading)
            .skip(1)
            .take_while(|line| !line.starts_with("### ") && !line.starts_with("## "))
            .filter_map(|line| line.strip_prefix("#### `")?.strip_suffix('`'))
            .collect();
        let shapes = UnitShape::ALL.into_iter().filter(|shape| shape.spec().family == family);
        let expected: Vec<&str> = shapes.map(|shape| shape.spec().slug).collect();
        expect(&mut problems, family.heading(), &code(&listed), &code(&expected));
    }
    problems
}

fn readme_counts() -> Vec<String> {
    let readme = read("README.md");
    [
        (doc_facts::generators().len(), "generators"),
        (doc_facts::solvers().len(), "solvers"),
        (UnitShape::ALL.len(), "cell shapes"),
    ]
    .iter()
    .map(|(count, label)| format!("{count} {label}"))
    .filter(|expected| !readme.contains(expected))
    .map(|expected| format!("should mention {expected}"))
    .collect()
}

/// The checked-in previews are what `cargo themes` draws, so they never drift from the themes.
fn theme_pictures() -> Vec<String> {
    let folder = Path::new("docs/assets/themes");
    let files = fs::read_dir(folder).expect("the pictures are there");
    let mut extra: BTreeSet<String> = files
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|file| file.ends_with(".svg"))
        .collect();
    let mut problems = Vec::new();
    for (name, drawn) in doc_facts::theme_pictures() {
        let file = format!("{name}.svg");
        if fs::read_to_string(folder.join(&file)).ok() != Some(drawn) {
            problems.push(format!("{file} is missing or out of date; run `cargo themes`"));
        }
        extra.remove(&file);
    }
    problems.extend(extra.iter().map(|file| format!("{file} belongs to no theme")));
    problems
}
