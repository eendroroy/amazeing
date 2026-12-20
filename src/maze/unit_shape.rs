use crate::maze::Node;
use crate::maze::tiling::{self, Tiling};
use std::fmt::Display;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum UnitShape {
    Triangle,
    Square,
    Rhombus,
    #[default]
    Hexagon,
    OctagonSquare,
    Brick,
    Cairo,
    Herringbone,
    ElongatedTriangular,
    Trihexagonal,
    SnubSquare,
    Rhombitrihexagonal,
    SnubHexagonal,
    TruncatedTrihexagonal,
    FloretPentagonal,
    Deltoidal,
    TetrakisSquare,
    /// Rings around a centre; see [`crate::maze::circular`].
    Circular,
    PrismaticPentagonal,
    Kisrhombille,
    Pythagorean,
    Basketweave,
    /// Irregular cells around scattered points, placed by the seed; see [`crate::maze::voronoi`].
    Voronoi(u32),
    /// Rhombi in a tiling with no repeating period; see [`crate::maze::penrose`].
    Penrose,
    /// Squares and 45° rhombi in an eightfold aperiodic tiling.
    AmmannBeenker,
}

/// A stable identifier for each shape family shown in pickers and docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShapeFamily {
    Regular,
    BricksAndWeaves,
    Tilings,
    PentagonsAndDuals,
    RoundAndIrregular,
}

impl ShapeFamily {
    pub const ALL: [ShapeFamily; 5] = [
        ShapeFamily::Regular,
        ShapeFamily::BricksAndWeaves,
        ShapeFamily::Tilings,
        ShapeFamily::PentagonsAndDuals,
        ShapeFamily::RoundAndIrregular,
    ];

    pub const fn heading(self) -> &'static str {
        match self {
            ShapeFamily::Regular => "Regular",
            ShapeFamily::BricksAndWeaves => "Bricks and weaves",
            ShapeFamily::Tilings => "Tilings",
            ShapeFamily::PentagonsAndDuals => "Pentagons and duals",
            ShapeFamily::RoundAndIrregular => "Round and irregular",
        }
    }
}

/// A stable, seedless shape identity. `UnitShape::Voronoi(seed)` maps to `Voronoi` here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitShapeKind {
    Triangle,
    Square,
    Rhombus,
    Hexagon,
    OctagonSquare,
    Brick,
    Cairo,
    Herringbone,
    ElongatedTriangular,
    Trihexagonal,
    SnubSquare,
    Rhombitrihexagonal,
    SnubHexagonal,
    TruncatedTrihexagonal,
    FloretPentagonal,
    Deltoidal,
    TetrakisSquare,
    Circular,
    PrismaticPentagonal,
    Kisrhombille,
    Pythagorean,
    Basketweave,
    Voronoi,
    Penrose,
    AmmannBeenker,
}

impl UnitShapeKind {
    pub const ALL: [UnitShapeKind; 25] = [
        UnitShapeKind::Triangle,
        UnitShapeKind::Square,
        UnitShapeKind::Rhombus,
        UnitShapeKind::Hexagon,
        UnitShapeKind::OctagonSquare,
        UnitShapeKind::Brick,
        UnitShapeKind::Cairo,
        UnitShapeKind::Herringbone,
        UnitShapeKind::ElongatedTriangular,
        UnitShapeKind::Trihexagonal,
        UnitShapeKind::SnubSquare,
        UnitShapeKind::Rhombitrihexagonal,
        UnitShapeKind::SnubHexagonal,
        UnitShapeKind::TruncatedTrihexagonal,
        UnitShapeKind::FloretPentagonal,
        UnitShapeKind::Deltoidal,
        UnitShapeKind::TetrakisSquare,
        UnitShapeKind::Circular,
        UnitShapeKind::PrismaticPentagonal,
        UnitShapeKind::Kisrhombille,
        UnitShapeKind::Pythagorean,
        UnitShapeKind::Basketweave,
        UnitShapeKind::Voronoi,
        UnitShapeKind::Penrose,
        UnitShapeKind::AmmannBeenker,
    ];

    pub const fn as_shape(self) -> UnitShape {
        match self {
            UnitShapeKind::Triangle => UnitShape::Triangle,
            UnitShapeKind::Square => UnitShape::Square,
            UnitShapeKind::Rhombus => UnitShape::Rhombus,
            UnitShapeKind::Hexagon => UnitShape::Hexagon,
            UnitShapeKind::OctagonSquare => UnitShape::OctagonSquare,
            UnitShapeKind::Brick => UnitShape::Brick,
            UnitShapeKind::Cairo => UnitShape::Cairo,
            UnitShapeKind::Herringbone => UnitShape::Herringbone,
            UnitShapeKind::ElongatedTriangular => UnitShape::ElongatedTriangular,
            UnitShapeKind::Trihexagonal => UnitShape::Trihexagonal,
            UnitShapeKind::SnubSquare => UnitShape::SnubSquare,
            UnitShapeKind::Rhombitrihexagonal => UnitShape::Rhombitrihexagonal,
            UnitShapeKind::SnubHexagonal => UnitShape::SnubHexagonal,
            UnitShapeKind::TruncatedTrihexagonal => UnitShape::TruncatedTrihexagonal,
            UnitShapeKind::FloretPentagonal => UnitShape::FloretPentagonal,
            UnitShapeKind::Deltoidal => UnitShape::Deltoidal,
            UnitShapeKind::TetrakisSquare => UnitShape::TetrakisSquare,
            UnitShapeKind::Circular => UnitShape::Circular,
            UnitShapeKind::PrismaticPentagonal => UnitShape::PrismaticPentagonal,
            UnitShapeKind::Kisrhombille => UnitShape::Kisrhombille,
            UnitShapeKind::Pythagorean => UnitShape::Pythagorean,
            UnitShapeKind::Basketweave => UnitShape::Basketweave,
            UnitShapeKind::Voronoi => UnitShape::Voronoi(0),
            UnitShapeKind::Penrose => UnitShape::Penrose,
            UnitShapeKind::AmmannBeenker => UnitShape::AmmannBeenker,
        }
    }
}

/// Canonical metadata for one shape kind. This is the single source for taxonomy and UI hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShapeSpec {
    pub kind: UnitShapeKind,
    pub slug: &'static str,
    pub family: ShapeFamily,
    pub preview_side: usize,
}

impl ShapeSpec {
    pub const fn of(kind: UnitShapeKind, slug: &'static str, family: ShapeFamily, preview_side: usize) -> Self {
        Self {
            kind,
            slug,
            family,
            preview_side,
        }
    }
}

impl UnitShape {
    /// Every supported shape, for iteration in tests and tooling.
    pub const ALL: [UnitShape; 25] = [
        UnitShape::Triangle,
        UnitShape::Square,
        UnitShape::Rhombus,
        UnitShape::Hexagon,
        UnitShape::OctagonSquare,
        UnitShape::Brick,
        UnitShape::Cairo,
        UnitShape::Herringbone,
        UnitShape::ElongatedTriangular,
        UnitShape::Trihexagonal,
        UnitShape::SnubSquare,
        UnitShape::Rhombitrihexagonal,
        UnitShape::SnubHexagonal,
        UnitShape::TruncatedTrihexagonal,
        UnitShape::FloretPentagonal,
        UnitShape::Deltoidal,
        UnitShape::TetrakisSquare,
        UnitShape::Circular,
        UnitShape::PrismaticPentagonal,
        UnitShape::Kisrhombille,
        UnitShape::Pythagorean,
        UnitShape::Basketweave,
        UnitShape::Voronoi(0),
        UnitShape::Penrose,
        UnitShape::AmmannBeenker,
    ];

    pub const fn kind(self) -> UnitShapeKind {
        match self {
            UnitShape::Triangle => UnitShapeKind::Triangle,
            UnitShape::Square => UnitShapeKind::Square,
            UnitShape::Rhombus => UnitShapeKind::Rhombus,
            UnitShape::Hexagon => UnitShapeKind::Hexagon,
            UnitShape::OctagonSquare => UnitShapeKind::OctagonSquare,
            UnitShape::Brick => UnitShapeKind::Brick,
            UnitShape::Cairo => UnitShapeKind::Cairo,
            UnitShape::Herringbone => UnitShapeKind::Herringbone,
            UnitShape::ElongatedTriangular => UnitShapeKind::ElongatedTriangular,
            UnitShape::Trihexagonal => UnitShapeKind::Trihexagonal,
            UnitShape::SnubSquare => UnitShapeKind::SnubSquare,
            UnitShape::Rhombitrihexagonal => UnitShapeKind::Rhombitrihexagonal,
            UnitShape::SnubHexagonal => UnitShapeKind::SnubHexagonal,
            UnitShape::TruncatedTrihexagonal => UnitShapeKind::TruncatedTrihexagonal,
            UnitShape::FloretPentagonal => UnitShapeKind::FloretPentagonal,
            UnitShape::Deltoidal => UnitShapeKind::Deltoidal,
            UnitShape::TetrakisSquare => UnitShapeKind::TetrakisSquare,
            UnitShape::Circular => UnitShapeKind::Circular,
            UnitShape::PrismaticPentagonal => UnitShapeKind::PrismaticPentagonal,
            UnitShape::Kisrhombille => UnitShapeKind::Kisrhombille,
            UnitShape::Pythagorean => UnitShapeKind::Pythagorean,
            UnitShape::Basketweave => UnitShapeKind::Basketweave,
            UnitShape::Voronoi(_) => UnitShapeKind::Voronoi,
            UnitShape::Penrose => UnitShapeKind::Penrose,
            UnitShape::AmmannBeenker => UnitShapeKind::AmmannBeenker,
        }
    }

    pub const fn spec(self) -> ShapeSpec {
        shape_spec(self.kind())
    }

    pub fn as_str(&self) -> &'static str {
        self.spec().slug
    }

    /// The description of a shape drawn from its polygons; `None` for the hand-made ones.
    pub fn tiling(self) -> Option<&'static Tiling> {
        Some(match self {
            UnitShape::OctagonSquare => &tiling::TRUNCATED_SQUARE,
            UnitShape::Cairo => &tiling::CAIRO,
            UnitShape::ElongatedTriangular => &tiling::ELONGATED_TRIANGULAR,
            UnitShape::Trihexagonal => &tiling::TRIHEXAGONAL,
            UnitShape::SnubSquare => &tiling::SNUB_SQUARE,
            UnitShape::Rhombitrihexagonal => &tiling::RHOMBITRIHEXAGONAL,
            UnitShape::SnubHexagonal => &tiling::SNUB_HEXAGONAL,
            UnitShape::TruncatedTrihexagonal => &tiling::TRUNCATED_TRIHEXAGONAL,
            UnitShape::FloretPentagonal => &tiling::FLORET_PENTAGONAL,
            UnitShape::Deltoidal => &tiling::DELTOIDAL,
            UnitShape::TetrakisSquare => &tiling::TETRAKIS_SQUARE,
            UnitShape::PrismaticPentagonal => &tiling::PRISMATIC_PENTAGONAL,
            UnitShape::Kisrhombille => &tiling::KISRHOMBILLE,
            UnitShape::Pythagorean => &tiling::PYTHAGOREAN,
            UnitShape::Basketweave => &tiling::BASKETWEAVE,
            _ => return None,
        })
    }

    pub fn sides(&self, node: Node) -> usize {
        if let Some(tiling) = self.tiling() {
            return tiling.neighbours(node.row, node.col).len();
        }
        match self {
            UnitShape::Triangle => 3,
            UnitShape::Square => 4,
            UnitShape::Rhombus => 4,
            UnitShape::Hexagon | UnitShape::Brick => 6,
            // The rim is no wall here, so a rim cell counts only the neighbours it has.
            UnitShape::Circular | UnitShape::Voronoi(_) | UnitShape::Penrose | UnitShape::AmmannBeenker => {
                node.neighbours_iter(self).count().max(1)
            }
            UnitShape::Herringbone => 6,
            _ => unreachable!("tilings are handled above"),
        }
    }
}

pub const fn shape_spec(kind: UnitShapeKind) -> ShapeSpec {
    use ShapeFamily::*;
    use UnitShapeKind::*;
    match kind {
        Triangle => ShapeSpec::of(Triangle, "triangle", Regular, 3),
        Square => ShapeSpec::of(Square, "square", Regular, 3),
        Rhombus => ShapeSpec::of(Rhombus, "rhombus", Regular, 3),
        Hexagon => ShapeSpec::of(Hexagon, "hexagon", Regular, 3),
        OctagonSquare => ShapeSpec::of(OctagonSquare, "octagon-square", Regular, 3),
        Brick => ShapeSpec::of(Brick, "brick", BricksAndWeaves, 3),
        Cairo => ShapeSpec::of(Cairo, "cairo", PentagonsAndDuals, 3),
        Herringbone => ShapeSpec::of(Herringbone, "herringbone", BricksAndWeaves, 3),
        ElongatedTriangular => ShapeSpec::of(ElongatedTriangular, "elongated-triangular", Tilings, 3),
        Trihexagonal => ShapeSpec::of(Trihexagonal, "trihexagonal", Tilings, 3),
        SnubSquare => ShapeSpec::of(SnubSquare, "snub-square", Tilings, 3),
        Rhombitrihexagonal => ShapeSpec::of(Rhombitrihexagonal, "rhombitrihexagonal", Tilings, 3),
        SnubHexagonal => ShapeSpec::of(SnubHexagonal, "snub-hexagonal", Tilings, 3),
        TruncatedTrihexagonal => ShapeSpec::of(TruncatedTrihexagonal, "truncated-trihexagonal", Tilings, 3),
        FloretPentagonal => ShapeSpec::of(FloretPentagonal, "floret-pentagonal", PentagonsAndDuals, 3),
        Deltoidal => ShapeSpec::of(Deltoidal, "deltoidal", PentagonsAndDuals, 3),
        TetrakisSquare => ShapeSpec::of(TetrakisSquare, "tetrakis-square", PentagonsAndDuals, 3),
        Circular => ShapeSpec::of(Circular, "circular", RoundAndIrregular, 7),
        PrismaticPentagonal => ShapeSpec::of(PrismaticPentagonal, "prismatic-pentagonal", PentagonsAndDuals, 3),
        Kisrhombille => ShapeSpec::of(Kisrhombille, "kisrhombille", PentagonsAndDuals, 3),
        Pythagorean => ShapeSpec::of(Pythagorean, "pythagorean", BricksAndWeaves, 3),
        Basketweave => ShapeSpec::of(Basketweave, "basketweave", BricksAndWeaves, 3),
        Voronoi => ShapeSpec::of(Voronoi, "voronoi", RoundAndIrregular, 3),
        Penrose => ShapeSpec::of(Penrose, "penrose", RoundAndIrregular, 6),
        AmmannBeenker => ShapeSpec::of(AmmannBeenker, "ammann-beenker", RoundAndIrregular, 6),
    }
}

impl FromStr for UnitShape {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // A Voronoi layout other than the first is named with its seed, as in `voronoi-42`.
        let seeded = s.strip_prefix("voronoi-").and_then(|seed| seed.parse().ok());
        // `octagon` was a shape through 0.14; it always made the same mazes as `square`.
        if s == "octagon" {
            return Ok(UnitShape::Square);
        }
        UnitShape::ALL
            .into_iter()
            .find(|shape| shape.as_str() == s)
            .or_else(|| seeded.map(UnitShape::Voronoi))
            .ok_or_else(|| format!("Unrecognized UnitShape: {s}"))
    }
}

impl Display for UnitShape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnitShape::Voronoi(seed) if *seed != 0 => write!(f, "{}-{seed}", self.as_str()),
            _ => f.write_str(self.as_str()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::NodeFactory;

    #[test]
    fn unit_shape_string_roundtrip_works() {
        for shape in UnitShape::ALL {
            let s = shape.to_string();
            assert_eq!(UnitShape::from_str(&s).unwrap(), shape);
            assert_eq!(shape.as_str(), s);
        }
        assert!(UnitShape::from_str("unknown").is_err());
        assert!(UnitShape::from_str("voronoi-x").is_err());
        let seeded = UnitShape::Voronoi(42);
        assert_eq!((seeded.to_string().as_str(), UnitShape::from_str("voronoi-42")), ("voronoi-42", Ok(seeded)));
    }

    /// The README's shape table lists every family under its heading, with its shapes in order.
    #[test]
    fn readme_lists_every_shape_under_its_family() {
        const README: &str = include_str!("../../README.md");
        for family in ShapeFamily::ALL {
            let start = format!("| {} | ", family.heading());
            let line = README
                .lines()
                .find(|line| line.starts_with(&start))
                .unwrap_or_else(|| panic!("{start}"));
            let listed: Vec<&str> = line.split('`').skip(1).step_by(2).collect();
            let specs = UnitShape::ALL.map(UnitShape::spec);
            let expected: Vec<&str> = specs
                .iter()
                .filter(|spec| spec.family == family)
                .map(|spec| spec.slug)
                .collect();
            assert_eq!(listed, expected, "{}", family.heading());
        }
    }

    #[test]
    fn old_octagon_reads_as_square() {
        assert_eq!(UnitShape::from_str("octagon"), Ok(UnitShape::Square));
    }

    #[test]
    fn variable_side_shapes_depend_on_row_parity() {
        let f = NodeFactory::new(4, 4);
        let even = f.at(0, 0).unwrap();
        let odd = f.at(1, 0).unwrap();

        assert_eq!(UnitShape::OctagonSquare.sides(even), 8);
        assert_eq!(UnitShape::OctagonSquare.sides(odd), 4);
        assert_eq!(UnitShape::Rhombus.sides(even), 4);
        assert_eq!(UnitShape::Rhombus.sides(odd), 4);
    }
}
