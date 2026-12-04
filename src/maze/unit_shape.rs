use crate::maze::Node;
use crate::maze::tiling::{self, Tiling};
use crate::util::IsDivisible;
use std::fmt::Display;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum UnitShape {
    Triangle,
    Square,
    Rhombus,
    #[default]
    Hexagon,
    Octagon,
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
    /// Rhombi that never repeat; see [`crate::maze::penrose`].
    Penrose,
}

impl UnitShape {
    /// Every supported shape, for iteration in tests and tooling.
    pub const ALL: [UnitShape; 25] = [
        UnitShape::Triangle,
        UnitShape::Square,
        UnitShape::Rhombus,
        UnitShape::Hexagon,
        UnitShape::Octagon,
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
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            UnitShape::Triangle => "triangle",
            UnitShape::Square => "square",
            UnitShape::Rhombus => "rhombus",
            UnitShape::Hexagon => "hexagon",
            UnitShape::Octagon => "octagon",
            UnitShape::OctagonSquare => "octagon-square",
            UnitShape::Brick => "brick",
            UnitShape::Cairo => "cairo",
            UnitShape::Herringbone => "herringbone",
            UnitShape::ElongatedTriangular => "elongated-triangular",
            UnitShape::Trihexagonal => "trihexagonal",
            UnitShape::SnubSquare => "snub-square",
            UnitShape::Rhombitrihexagonal => "rhombitrihexagonal",
            UnitShape::SnubHexagonal => "snub-hexagonal",
            UnitShape::TruncatedTrihexagonal => "truncated-trihexagonal",
            UnitShape::FloretPentagonal => "floret-pentagonal",
            UnitShape::Deltoidal => "deltoidal",
            UnitShape::TetrakisSquare => "tetrakis-square",
            UnitShape::Circular => "circular",
            UnitShape::PrismaticPentagonal => "prismatic-pentagonal",
            UnitShape::Kisrhombille => "kisrhombille",
            UnitShape::Pythagorean => "pythagorean",
            UnitShape::Basketweave => "basketweave",
            UnitShape::Voronoi(_) => "voronoi",
            UnitShape::Penrose => "penrose",
        }
    }

    /// The description of a shape drawn from its polygons; `None` for the older shapes.
    pub fn tiling(self) -> Option<&'static Tiling> {
        Some(match self {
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
            UnitShape::Cairo => 5,
            // The rim is no wall here, so a rim cell counts only the neighbours it has.
            UnitShape::Circular | UnitShape::Voronoi(_) | UnitShape::Penrose => {
                node.neighbours_iter(self).count().max(1)
            }
            UnitShape::Herringbone => 6,
            UnitShape::Octagon => 4,
            UnitShape::OctagonSquare => {
                if node.row.is_even() {
                    8
                } else {
                    4
                }
            }
            _ => unreachable!("tilings are handled above"),
        }
    }
}

impl FromStr for UnitShape {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // A Voronoi layout other than the first is named with its seed, as in `voronoi-42`.
        let seeded = s.strip_prefix("voronoi-").and_then(|seed| seed.parse().ok());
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
