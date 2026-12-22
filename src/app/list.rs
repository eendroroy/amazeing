//! `amazeing list`: the shapes, generators, solvers or themes, with what each is.

use crate::cli::{ListArgs, ListKind};
use crate::engine::{GENERATORS, SOLVERS};
use crate::maze::UnitShape;
use clap::ValueEnum;
use serde_json::{Value, json};

/// One line of the list: its name, its group, and what it is.
fn rows(kind: ListKind) -> Vec<(String, String, String)> {
    let name = |value: &dyn Fn() -> Option<clap::builder::PossibleValue>| {
        value().map(|value| value.get_name().to_owned()).unwrap_or_default()
    };
    match kind {
        ListKind::Shapes => UnitShape::ALL
            .into_iter()
            .map(|shape| {
                let spec = shape.spec();
                (spec.slug.to_owned(), spec.family.heading().to_owned(), String::new())
            })
            .collect(),
        ListKind::Generators => GENERATORS
            .iter()
            .map(|row| {
                let mut about = row.about.to_owned();
                if row.needs_goal {
                    about.push_str("; needs a goal");
                }
                (name(&|| row.kind.to_possible_value()), row.group.heading().to_owned(), about)
            })
            .collect(),
        ListKind::Solvers => SOLVERS
            .iter()
            .map(|row| (name(&|| row.kind.to_possible_value()), row.group.heading().to_owned(), row.about.to_owned()))
            .collect(),
        ListKind::Themes => crate::gui::themes::all()
            .iter()
            .map(|(id, scheme)| ((*id).to_owned(), scheme.category().key().to_owned(), scheme.name_key().to_owned()))
            .collect(),
    }
}

/// The list as JSON: an array of objects, keys named for what they hold.
fn as_json(kind: ListKind, rows: &[(String, String, String)]) -> Value {
    let group = match kind {
        ListKind::Shapes => "family",
        ListKind::Themes => "category",
        ListKind::Generators | ListKind::Solvers => "group",
    };
    Value::Array(
        rows.iter()
            .map(|(name, kin, about)| {
                if kind == ListKind::Themes {
                    // A theme's id is what `--theme` and the settings take; its name is the key the app translates.
                    let light = crate::gui::themes::all()
                        .iter()
                        .any(|(theme, scheme)| theme == name && scheme.is_light());
                    let tone = if light { "light" } else { "dark" };
                    return json!({ "id": name, "name": about, group: kin, "tone": tone });
                }
                let mut object = json!({ "name": name, group: kin });
                if !about.is_empty() {
                    object["about"] = json!(about);
                }
                object
            })
            .collect(),
    )
}

pub(super) fn run(args: &ListArgs) {
    let rows = rows(args.kind);
    if args.json {
        println!("{}", as_json(args.kind, &rows));
        return;
    }
    let width = |pick: fn(&(String, String, String)) -> usize| rows.iter().map(pick).max().unwrap_or(0);
    let (names, groups) = (width(|row| row.0.chars().count()), width(|row| row.1.chars().count()));
    for (name, group, about) in &rows {
        let line = format!("{name:names$}  {group:groups$}  {about}");
        println!("{}", line.trim_end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_list_names_each_item_once_and_its_json_reads_back() {
        for &kind in ListKind::value_variants() {
            let rows = rows(kind);
            assert!(!rows.is_empty(), "{kind:?}");
            let mut names: Vec<_> = rows.iter().map(|row| row.0.clone()).collect();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), rows.len(), "{kind:?}: names repeat");
            let text = as_json(kind, &rows).to_string();
            let read: Vec<Value> = serde_json::from_str(&text).unwrap();
            assert_eq!(read.len(), rows.len());
        }
        let generators = rows(ListKind::Generators);
        assert!(generators.iter().all(|row| !row.2.is_empty()), "each generator says what it makes");
        assert!(rows(ListKind::Shapes).iter().any(|row| row.0 == "square"));
    }

    #[test]
    fn themes_list_their_category_and_tone() {
        let rows = rows(ListKind::Themes);
        let row = |name: &str| rows.iter().find(|row| row.0 == name).unwrap().1.clone();
        assert_eq!(row("twilight-aurora"), "night");
        assert_eq!(row("grayscale"), "single_hue");
        assert_eq!(row("paper-day"), "light");
        assert!(rows.iter().any(|row| row.0 == "ink-night" && row.2 == "ink_night"));
        let json = as_json(ListKind::Themes, &rows);
        let paper = json.as_array().unwrap().iter().find(|o| o["id"] == "paper-day").unwrap();
        assert_eq!(
            (&paper["name"], &paper["category"], &paper["tone"]),
            (&json!("paper_day"), &json!("light"), &json!("light"))
        );
    }
}
