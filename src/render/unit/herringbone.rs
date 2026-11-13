use crate::render::unit::polygon::{Point, polygon_unit_shape};

/// Herringbone bricks (2x1 units). `col / 2` picks the block in the row and `col % 2` the brick
/// (horizontal, vertical). Each row is shifted one unit right of the previous one, repeating every
/// four rows, which produces the zig-zag pattern.
fn corners(row: usize, col: usize) -> Vec<Point> {
    let (block, vertical) = (col / 2, col % 2 == 1);
    let x = (4 * block + row % 4) as f32;
    let (y, w, h) = if vertical { (row as f32 + 1., 1., 2.) } else { (row as f32, 2., 1.) };
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

polygon_unit_shape!(HerringboneUnitShapeFactory, 22., corners);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::UnitShape;
    use crate::render::unit::polygon::testing::*;

    #[test]
    fn topology_matches_geometry() {
        assert_topology_matches_geometry(UnitShape::Herringbone, corners, 1.);
    }

    #[test]
    fn bricks_do_not_overlap() {
        let mut covered = std::collections::HashSet::new();
        for row in 0..12 {
            for col in 0..16 {
                let poly = corners(row, col);
                for x in poly[0].0 as i32..poly[2].0 as i32 {
                    for y in poly[0].1 as i32..poly[2].1 as i32 {
                        assert!(covered.insert((x, y)), "overlap at ({x},{y}) from ({row},{col})");
                    }
                }
            }
        }
    }
}
