//! Cuts a blank grid to the shape of a black and white picture.

use super::GridError;
use crate::geometry::{factory_for, perimeter_inset};
use crate::maze::{BLOCK, Maze, Node, VOID};
use image::RgbaImage;
use std::collections::VecDeque;
use std::path::Path;

pub(crate) fn load_mask(path: &Path) -> Result<RgbaImage, GridError> {
    image::open(path)
        .map(|image| image.to_rgba8())
        .map_err(|error| GridError::MaskRead {
            path: path.to_owned(),
            error: error.to_string(),
        })
}

/// The picture held in `data`, as a file of one holds it.
pub(crate) fn decode_mask(data: &[u8]) -> image::ImageResult<RgbaImage> {
    image::load_from_memory(data).map(|image| image.to_rgba8())
}

/// Whether the picture marks this point, given as fractions of its size, as part of the maze.
fn is_dark(mask: &RgbaImage, x: f32, y: f32) -> bool {
    let along = |fraction: f32, length: u32| ((fraction * length as f32).max(0.0) as u32).min(length - 1);
    let [r, g, b, a] = mask.get_pixel(along(x, mask.width()), along(y, mask.height())).0;
    let light = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
    a >= 128 && light < 128
}

/// Connected groups of blank cells, each as a list of cells.
fn regions(maze: &Maze) -> Vec<Vec<Node>> {
    let factory = maze.factory();
    let mut seen = vec![false; maze.rows() * maze.cols()];
    let index = |node: Node| node.row * maze.cols() + node.col;
    let mut found = vec![];
    for start in (0..maze.rows() * maze.cols()).filter_map(|i| factory.at(i / maze.cols(), i % maze.cols())) {
        if maze[start] != BLOCK || std::mem::replace(&mut seen[index(start)], true) {
            continue;
        }
        let (mut region, mut queue) = (vec![], VecDeque::from([start]));
        while let Some(node) = queue.pop_front() {
            region.push(node);
            for next in node.neighbours_block_iter(maze, &maze.unit_shape) {
                if !std::mem::replace(&mut seen[index(next)], true) {
                    queue.push_back(next);
                }
            }
        }
        found.push(region);
    }
    found
}

/// Moves cells outside the dark parts of `mask` out of the maze. The picture is stretched over
/// the whole grid. Only the largest connected part is kept, as a generator could not reach the
/// others; returns how many were dropped.
pub(crate) fn apply_mask(maze: &mut Maze, mask: &RgbaImage) -> Result<usize, GridError> {
    if mask.width() == 0 || mask.height() == 0 {
        return Err(GridError::MaskEmpty);
    }
    let factory = factory_for(maze.unit_shape, 1.0);
    let (width, height) = factory.wh_for(maze.rows(), maze.cols());
    let inset = perimeter_inset(1.0);
    let (rows, cols) = (maze.rows(), maze.cols());
    for (r, row) in maze.data.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate().filter(|(_, cell)| **cell == BLOCK) {
            let points = factory.polygon_in(r, c, rows, cols);
            let x = points.iter().map(|p| p.0).sum::<f32>() / points.len() as f32;
            let y = points.iter().map(|p| p.1).sum::<f32>() / points.len() as f32;
            let across = (x - inset) / (width as f32 - 2.0 * inset);
            let down = (y - inset) / (height as f32 - 2.0 * inset);
            if !is_dark(mask, across, down) {
                *cell = VOID;
            }
        }
    }
    let mut found = regions(maze);
    found.sort_by_key(|region| std::cmp::Reverse(region.len()));
    if found.is_empty() {
        return Err(GridError::MaskNoCells);
    }
    for node in found.iter().skip(1).flatten() {
        maze[*node] = VOID;
    }
    Ok(found.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::blank_maze;
    use crate::maze::{OPEN, Random, UnitShape, generator};
    use image::Rgba;

    const BLACK: Rgba<u8> = Rgba([0, 0, 0, 255]);
    const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);

    #[test]
    fn dark_pixels_form_the_maze_and_generators_stay_inside() {
        // Left half dark, right half light.
        let mask = RgbaImage::from_fn(40, 20, |x, _| if x < 20 { BLACK } else { WHITE });
        for shape in UnitShape::ALL {
            let mut maze = blank_maze(shape, 21, 21, 1.0);
            let before = maze.data.clone();
            apply_mask(&mut maze, &mask).unwrap();
            let count = |data: &[Vec<i8>]| data.iter().flatten().filter(|&&c| c == BLOCK).count();
            let (kept, all) = (count(&maze.data), count(&before));
            assert!(kept > all / 4 && kept < all * 3 / 4, "{shape}: {kept} of {all}");

            let shaped = maze.clone();
            // dfs only opens a source with at most one neighbour missing, so take an inner cell.
            let region = regions(&maze).remove(0);
            let inner = |node: &&Node| node.neighbours_block_iter(&maze, &shape).count() == shape.sides(**node);
            let source = *region[region.len() / 2..].iter().find(inner).unwrap();
            generator::dfs(&mut maze, &mut Random::new(1), &[source]).run();
            for (made, blank) in maze.data.iter().flatten().zip(shaped.data.iter().flatten()) {
                assert_eq!(*made == VOID, *blank == VOID, "{shape}");
            }
            assert_eq!(maze[source], OPEN, "{shape}");
        }
    }

    #[test]
    fn only_the_largest_part_is_kept() {
        let mask = RgbaImage::from_fn(30, 10, |x, _| match x {
            0..14 => BLACK,
            24.. => BLACK,
            _ => WHITE,
        });
        let mut maze = blank_maze(UnitShape::Square, 15, 30, 1.0);
        assert_eq!(apply_mask(&mut maze, &mask), Ok(1));
        assert_eq!(regions(&maze).len(), 1);
    }

    #[test]
    fn unusable_masks_are_reported() {
        let mut maze = blank_maze(UnitShape::Square, 5, 5, 1.0);
        for color in [WHITE, Rgba([0, 0, 0, 0])] {
            assert!(apply_mask(&mut maze.clone(), &RgbaImage::from_pixel(4, 4, color)).is_err());
        }
        assert!(apply_mask(&mut maze, &RgbaImage::new(0, 0)).is_err());
        assert!(load_mask(Path::new("/no/such/mask.png")).is_err());
    }
}
