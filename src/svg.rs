//! Maze drawings as SVG.

use crate::cli::ColorScheme;
use crate::engine::Heat;
use crate::geometry::centres::{BRIDGE_INSET, BRIDGE_WIDTH, Stub, bridge_sides, pair_color, seam_stubs, stair_marks};
use crate::geometry::walls::{WALL_WIDTH, maze_walls, outlines};
use crate::geometry::{Point, corner_samples, factory_for, perimeter_inset, rounded};
use crate::maze::{BLOCK, Maze, Node, OPEN, Terrain};
use std::fmt::Write;

pub(crate) fn open_color(scheme: &ColorScheme, terrain: Terrain) -> u32 {
    match terrain {
        Terrain::Plain => scheme.color_open,
        Terrain::Mud => scheme.color_mud,
        Terrain::Water => scheme.color_water,
    }
}

/// How much of mud's or water's own colour shows through a run's mark on it, out of 255.
pub(crate) const GROUND_SHOWS: u8 = 90;
/// How much of a passage cell color remains in the walls-only interior.
pub(crate) const WALL_ONLY_TINT: u8 = 32;

/// A run's mark on a cell of `terrain`: plain ground takes the mark as it is, while mud and water mix
/// their own colour in, so they stay told apart under a trail, a route or a heatmap.
pub(crate) fn on_ground(scheme: &ColorScheme, mark: u32, terrain: Terrain) -> u32 {
    match terrain {
        Terrain::Plain => mark,
        _ => blend(mark, open_color(scheme, terrain), GROUND_SHOWS),
    }
}

/// The colour of every cell, row by row, with `heat` and then `path` drawn over the maze.
pub(crate) fn cell_colors(maze: &Maze, scheme: &ColorScheme, path: &[Node], heat: &Heat) -> Vec<Vec<u32>> {
    let color = |r: usize, c: usize| match maze.data[r][c] {
        OPEN => open_color(scheme, maze.terrain(r, c)),
        BLOCK => scheme.color_block,
        _ => scheme.color_bg,
    };
    let mut fills: Vec<Vec<u32>> = (0..maze.rows())
        .map(|r| (0..maze.cols()).map(|c| color(r, c)).collect())
        .collect();
    for &(node, level) in heat {
        let heat = blend(scheme.color_heat_low, scheme.color_heat_high, level);
        fills[node.row][node.col] = on_ground(scheme, heat, maze.terrain(node.row, node.col));
    }
    for node in path {
        fills[node.row][node.col] = on_ground(scheme, scheme.color_path, maze.terrain(node.row, node.col));
    }
    if let (Some(source), Some(destination)) = (path.first(), path.last()) {
        fills[source.row][source.col] = scheme.color_source;
        fills[destination.row][destination.col] = scheme.color_destination;
    }
    fills
}

/// How a maze picture is drawn.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Look {
    pub(crate) zoom: f32,
    pub(crate) perimeter: bool,
    /// Bars marking passages across a wrapped grid's joined edges.
    pub(crate) seam_marks: bool,
    /// Passages grown until they meet, wall cells left out, and walls drawn as lines.
    pub(crate) thin_walls: bool,
    pub(crate) walls_only: bool,
    /// How thick thin walls are, in pixels at zoom 1.
    pub(crate) wall_width: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            perimeter: false,
            seam_marks: true,
            thin_walls: false,
            walls_only: false,
            wall_width: WALL_WIDTH,
        }
    }
}

/// Draws the maze as the window does. A non-empty `path` is highlighted, with its first and
/// last cells shown as the source and destination. `heat` colours cells underneath it.
pub(crate) fn to_svg(maze: &Maze, scheme: &ColorScheme, look: Look, path: &[Node], heat: &Heat) -> String {
    let Look {
        zoom,
        perimeter,
        seam_marks,
        thin_walls,
        walls_only,
        ..
    } = look;
    let factory = factory_for(maze.unit_shape, zoom);
    let (width, height) = factory.wh_for(maze.rows(), maze.cols());
    let fills = cell_colors(maze, scheme, path, heat);
    let tiles = (thin_walls || walls_only).then(|| outlines(maze, zoom));
    let samples = corner_samples(maze.rows() * maze.cols());

    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"0 0 {width} {height}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#{:06x}\"/>\n",
        scheme.color_bg
    );
    for (r, row) in fills.iter().enumerate() {
        for (c, &fill) in row.iter().enumerate() {
            // Void cells already match the background, as wall cells do when walls are thin.
            let corners = match &tiles {
                Some(_) if maze.data[r][c] != OPEN => continue,
                Some(tiles) => tiles[r * maze.cols() + c].clone(),
                None => rounded(&factory.polygon_in(r, c, maze.rows(), maze.cols()), zoom, samples),
            };
            if fill == scheme.color_bg || corners.is_empty() {
                continue;
            }
            let fill = if walls_only {
                blend(scheme.color_bg, fill, WALL_ONLY_TINT)
            } else {
                fill
            };
            cell_svg(&mut svg, &corners, fill);
        }
    }
    match &tiles {
        Some(tiles) if walls_only => coloured_walls_svg(&mut svg, maze, tiles, &fills, look),
        Some(tiles) => walls_svg(&mut svg, maze, tiles, scheme.color_block, look),
        None => {}
    }
    let polygons: Vec<Vec<Point>> = (0..maze.rows() * maze.cols())
        .map(|i| factory.polygon_in(i / maze.cols(), i % maze.cols(), maze.rows(), maze.cols()))
        .collect();
    // Thin walls already close the bridges' sides off; block walls need a line across each.
    if tiles.is_none() {
        bridges_svg(&mut svg, maze, &polygons, scheme.color_block);
    }
    for mark in stair_marks(maze, &polygons) {
        let points: Vec<String> = mark.points.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect();
        let _ = writeln!(svg, "<polygon points=\"{}\" fill=\"#{:06x}\"/>", points.join(" "), pair_color(mark.pair));
    }
    if seam_marks {
        seams_svg(&mut svg, maze, &polygons);
    }
    if perimeter {
        let inset = perimeter_inset(zoom);
        let _ = writeln!(
            svg,
            "<rect x=\"{inset}\" y=\"{inset}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#{:06x}\"/>",
            width as f32 - 2. * inset,
            height as f32 - 2. * inset,
            scheme.color_perimeter
        );
    }
    svg.push_str("</svg>\n");
    svg
}

fn cell_svg(svg: &mut String, corners: &[Point], fill: u32) {
    svg.push_str("<polygon points=\"");
    for (i, (x, y)) in corners.iter().enumerate() {
        let separator = if i == 0 { "" } else { " " };
        let _ = write!(svg, "{separator}{x:.2},{y:.2}");
    }
    let _ = writeln!(svg, "\" fill=\"#{fill:06x}\"/>");
}

/// Walls alone, each in the colour of the passage it belongs to.
fn coloured_walls_svg(svg: &mut String, maze: &Maze, tiles: &[Vec<Point>], fills: &[Vec<u32>], look: Look) {
    let Look { zoom, wall_width, .. } = look;
    for (index, ((ax, ay), (bx, by))) in crate::geometry::walls::owned_walls(maze, tiles, zoom) {
        let fill = fills[index / maze.cols()][index % maze.cols()];
        let _ = writeln!(
            svg,
            "<path d=\"M{ax:.2},{ay:.2}L{bx:.2},{by:.2}\" fill=\"none\" stroke=\"#{fill:06x}\" stroke-width=\"{:.2}\" stroke-linecap=\"square\"/>",
            wall_width * zoom
        );
    }
}

/// Every thin wall as one path.
fn walls_svg(svg: &mut String, maze: &Maze, tiles: &[Vec<Point>], block: u32, look: Look) {
    let Look { zoom, wall_width, .. } = look;
    let walls = maze_walls(maze, tiles, zoom);
    if !walls.is_empty() {
        svg.push_str("<path d=\"");
        for (i, ((ax, ay), (bx, by))) in walls.into_iter().enumerate() {
            let separator = if i == 0 { "" } else { " " };
            let _ = write!(svg, "{separator}M{ax:.2},{ay:.2}L{bx:.2},{by:.2}");
        }
        let _ = writeln!(
            svg,
            "\" fill=\"none\" stroke=\"#{:06x}\" stroke-width=\"{:.2}\" stroke-linecap=\"square\"/>",
            block,
            wall_width * zoom
        );
    }
}

/// A line along both sides of each bridge.
fn bridges_svg(svg: &mut String, maze: &Maze, polygons: &[Vec<Point>], block: u32) {
    let cell = polygons.iter().find(|p| !p.is_empty()).map_or(1.0, |p| {
        let xs = p.iter().map(|q| q.0);
        xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min)
    });
    for (from, to) in bridge_sides(maze, polygons, BRIDGE_INSET) {
        let _ = writeln!(
            svg,
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#{:06x}\" stroke-width=\"{:.2}\"/>",
            from.0,
            from.1,
            to.0,
            to.1,
            block,
            (cell * BRIDGE_WIDTH).max(1.0)
        );
    }
}

/// Each passage across a joined edge gets a bar on both sides, in a colour of its own.
fn seams_svg(svg: &mut String, maze: &Maze, polygons: &[Vec<Point>]) {
    for Stub { pair, from, to } in seam_stubs(maze, polygons) {
        let width = ((to.0 - from.0).hypot(to.1 - from.1) * 0.45).max(1.0);
        let _ = writeln!(
            svg,
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#{:06x}\" stroke-width=\"{width:.2}\" stroke-linecap=\"round\"/>",
            from.0,
            from.1,
            to.0,
            to.1,
            pair_color(pair)
        );
    }
}

/// The colour `level`/255 of the way from `low` to `high`.
pub(crate) fn blend(low: u32, high: u32, level: u8) -> u32 {
    let channel = |shift: u32| {
        let (low, high) = ((low >> shift) & 0xff, (high >> shift) & 0xff);
        let level = u32::from(level);
        ((low * (255 - level) + high * level) / 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{NodeFactory, UnitShape, VOID};

    #[test]
    fn a_route_over_mud_and_water_lets_the_ground_show() {
        let scheme = ColorScheme::default();
        let mut maze = Maze::new(UnitShape::Square, 1, 4, OPEN);
        maze.set_terrain(0, 1, Terrain::Mud);
        maze.set_terrain(0, 2, Terrain::Water);
        let path: Vec<Node> = (0..4).map(|col| NodeFactory::new(1, 4).at(0, col).unwrap()).collect();
        let fills = &cell_colors(&maze, &scheme, &path, &vec![])[0];
        assert_eq!(fills[0], scheme.color_source);
        assert_eq!(fills[1], blend(scheme.color_path, scheme.color_mud, GROUND_SHOWS));
        assert_eq!(fills[2], blend(scheme.color_path, scheme.color_water, GROUND_SHOWS));
        assert_eq!(fills[3], scheme.color_destination);
        assert_eq!(on_ground(&scheme, scheme.color_path, Terrain::Plain), scheme.color_path);
    }

    #[test]
    fn svg_has_one_polygon_per_visible_cell_for_every_shape() {
        let scheme = ColorScheme::default();
        for shape in UnitShape::ALL {
            // A small Penrose grid is mostly void places; it is covered by its own tests.
            if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
                continue;
            }
            let mut maze = Maze::new(shape, 5, 6, OPEN);
            maze.data[0][0] = VOID;
            maze.data[0][1] = BLOCK;
            let factory = NodeFactory::new(5, 6);
            let path = [factory.at(1, 0).unwrap(), factory.at(1, 1).unwrap(), factory.at(1, 2).unwrap()];

            let look = Look {
                perimeter: true,
                seam_marks: true,
                ..Look::default()
            };
            let svg = to_svg(&maze, &scheme, look, &path, &vec![]);

            // Rings of 1, 6, 12, 12 and 24 cells leave only 6 places each in these 5 rows.
            let visible = if shape == UnitShape::Circular { 24 } else { 29 };
            assert_eq!(svg.matches("<polygon").count(), visible, "{shape}");
            for color in [scheme.color_path, scheme.color_source, scheme.color_destination] {
                assert_eq!(svg.matches(&format!("fill=\"#{color:06x}\"")).count(), 1, "{shape}");
            }
            assert!(svg.contains("stroke=") && svg.ends_with("</svg>\n"), "{shape}");
        }
    }

    #[test]
    fn thin_walls_are_as_thick_as_asked_at_the_zoom() {
        let maze = Maze::new(UnitShape::Hexagon, 3, 3, OPEN);
        let look = Look {
            zoom: 2.0,
            thin_walls: true,
            walls_only: false,
            wall_width: 4.5,
            ..Look::default()
        };
        let svg = to_svg(&maze, &ColorScheme::default(), look, &[], &vec![]);
        assert!(svg.contains("stroke-width=\"9.00\""), "{svg}");
    }

    #[test]
    fn heat_colours_cells_without_hiding_the_path() {
        let scheme = ColorScheme::default();
        let maze = Maze::new(UnitShape::Square, 1, 3, OPEN);
        let f = NodeFactory::new(1, 3);
        let at = |c| f.at(0, c).unwrap();
        let heat = vec![(at(0), 0), (at(1), 255), (at(2), 255)];
        let svg = to_svg(&maze, &scheme, Look::default(), &[at(0)], &heat);
        assert_eq!(svg.matches(&format!("{:06x}", scheme.color_heat_high)).count(), 2);
        assert_eq!(svg.matches(&format!("{:06x}", scheme.color_heat_low)).count(), 0);
        assert_eq!(blend(0x000000, 0xff8000, 128), 0x804000);
    }

    #[test]
    fn passages_across_a_joined_edge_are_marked_in_matching_colours() {
        let mut maze =
            crate::engine::wrapped_blank(UnitShape::Square, 5, 6, crate::maze::Wrap::Horizontal, 1.0).unwrap();
        maze.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
        let svg = to_svg(&maze, &ColorScheme::default(), Look::default(), &[], &vec![]);
        // Five rows cross the edge, each marked on both sides.
        assert_eq!(svg.matches("<line ").count(), 10);
        assert_eq!(svg.matches(&format!("stroke=\"#{:06x}\"", pair_color(0))).count(), 2);
        let hidden = Look {
            seam_marks: false,
            ..Look::default()
        };
        assert!(!to_svg(&maze, &ColorScheme::default(), hidden, &[], &vec![]).contains("<line "));
        let flat =
            to_svg(&Maze::new(UnitShape::Square, 5, 6, OPEN), &ColorScheme::default(), Look::default(), &[], &vec![]);
        assert!(!flat.contains("<line "));
    }
}
