//! What the docs say about the app, for `cargo check-docs` (`tools/xtask/src/bin/check-docs.rs`) to hold them to. Not a
//! stable interface.

pub use crate::app::preview::built_in as theme_pictures;
use crate::cli::ArgHeuristic;
use crate::engine::{GENERATORS, Limits, SOLVERS};
use crate::maze::UnitShape;
use clap::ValueEnum;

/// A generator or solver, as its row of the docs' table gives it.
pub struct Algorithm {
    pub name: String,
    pub aliases: Vec<String>,
    pub about: &'static str,
    /// Phrases of a generator's Limits column, each with whether its row holds it.
    pub limits: Vec<(&'static str, bool)>,
    /// Uses the chosen heuristic.
    pub heuristic: bool,
}

fn aliases(kind: &impl ValueEnum) -> Vec<String> {
    let value = kind.to_possible_value().expect("no kind is hidden");
    value.get_name_and_aliases().skip(1).map(str::to_owned).collect()
}

pub fn generators() -> Vec<Algorithm> {
    let limits = |limits: Limits, needs_goal: bool| {
        let circular = matches!(limits, Limits::Labyrinth(_));
        let rooms = circular || matches!(limits, Limits::Rooms | Limits::RoomsFourByFour);
        vec![
            ("Needs a destination", needs_goal),
            ("grids", limits != Limits::Any),
            ("ircular grids", circular),
            ("one source", rooms),
            ("at least 4 by 4", limits == Limits::RoomsFourByFour),
        ]
    };
    GENERATORS
        .iter()
        .map(|row| Algorithm {
            name: row.kind.to_string(),
            aliases: aliases(&row.kind),
            about: row.about,
            limits: limits(row.limits, row.needs_goal),
            heuristic: row.heuristic,
        })
        .collect()
}

pub fn solvers() -> Vec<Algorithm> {
    SOLVERS
        .iter()
        .map(|row| Algorithm {
            name: row.kind.to_string(),
            aliases: aliases(&row.kind),
            about: row.about,
            limits: vec![],
            heuristic: row.heuristic,
        })
        .collect()
}

/// Each heuristic, with the shapes it never overestimates on.
pub fn heuristics() -> Vec<(String, Vec<UnitShape>)> {
    ArgHeuristic::value_variants()
        .iter()
        .map(|heuristic| {
            let safe = UnitShape::ALL.into_iter().filter(|shape| heuristic.kind().safe_on(shape));
            (heuristic.to_string(), safe.collect())
        })
        .collect()
}
