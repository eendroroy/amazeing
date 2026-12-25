//! The picture on a theme's card: a small maze part way through a search, in the theme's colours.

use super::*;
use crate::maze::{Random, generator, solver};
use std::sync::LazyLock;

/// Rows and columns of the maze, for a picture of 8 by 5.
const SIDES: (usize, usize) = (10, 15);
/// Which maze it is: one whose route bends through all of the picture.
const SEED: u32 = 87;
/// How much of the search the picture shows, in tenths.
const SEARCHED: usize = 6;

/// The maze and what is marked on it, the same for every theme.
static SAMPLE: LazyLock<(Maze, Vec<(Node, Mark)>)> = LazyLock::new(|| {
    let (rows, cols) = SIDES;
    let mut maze = Maze::new(UnitShape::Hexagon, rows, cols, BLOCK);
    let ends = [(0, 0), (rows - 1, cols - 1)];
    let start = maze.factory().at(0, 0).expect("the first cell is on the grid");
    generator::dfs(&mut maze, &mut Random::new(SEED), &[start]).run();
    let open = |(row, col): (usize, usize)| {
        let nodes = maze
            .data
            .iter()
            .enumerate()
            .flat_map(|(r, line)| (0..line.len()).map(move |c| (r, c)));
        let open = nodes.filter(|&(r, c)| maze.data[r][c] == OPEN);
        let (r, c) = open
            .min_by_key(|&(r, c)| r.abs_diff(row) + c.abs_diff(col))
            .expect("it has passages");
        maze.factory().at(r, c).expect("it is on the grid")
    };
    let [start, goal] = ends.map(open);
    let mut reached = vec![];
    let route = solver::bfs(&maze, start, goal).heads(&mut |cell| reached.push(cell));
    reached.truncate(reached.len() * SEARCHED / 10);
    let marks = reached.into_iter().map(|node| (node, Mark::Traversed));
    let marks = marks.chain(route.into_iter().map(|node| (node, Mark::Path)));
    let marks = marks.chain([(start, Mark::Source), (goal, Mark::Destination)]).collect();
    (maze, marks)
});

/// A theme's picture as it was last drawn, kept until something about it changes.
#[derive(Clone)]
struct Kept {
    scheme: ColorScheme,
    area: Rect,
    density: f32,
    mesh: Arc<Mesh>,
}

impl Kept {
    fn new(scheme: &ColorScheme, area: Rect, density: f32) -> Self {
        let (maze, marks) = &*SAMPLE;
        let mut canvas = Canvas::new(maze.clone(), scheme);
        canvas.view = Viewport::fit(canvas.size, area.size());
        canvas.density = density;
        canvas.detail = Some(Detail::of(canvas.cell_size * canvas.view.scale * density, None));
        canvas.apply(marks);
        let mesh = canvas.with_cache(area, |scene, cache| scene.mesh(cache));
        Self {
            scheme: scheme.clone(),
            area,
            density,
            mesh,
        }
    }

    /// The same picture in `area`, moved there if it is as large.
    fn put(&mut self, scheme: &ColorScheme, area: Rect, density: f32) {
        if self.density != density || self.area.size() != area.size() || self.scheme != *scheme {
            *self = Self::new(scheme, area, density);
        } else if self.area != area {
            Arc::make_mut(&mut self.mesh).translate(area.min - self.area.min);
            self.area = area;
        }
    }
}

/// Paints the sample maze in the colours of the theme called `name`, filling `area` as the canvas would.
pub(in crate::gui) fn paint_sample(ui: &egui::Ui, name: &str, scheme: &ColorScheme, area: Rect) {
    let (id, density) = (egui::Id::unique(("theme sample", name)), ui.ctx().pixels_per_point());
    let mesh = ui.data_mut(|data| {
        let kept = data.get_temp_mut_or_insert_with(id, || Kept::new(scheme, area, density));
        kept.put(scheme, area, density);
        kept.mesh.clone()
    });
    ui.painter()
        .with_clip_rect(area.intersect(ui.clip_rect()))
        .add(Shape::Mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_shows_a_search_a_route_and_both_ends() {
        let mut shown = std::collections::HashMap::new();
        shown.extend(SAMPLE.1.iter().map(|&(node, mark)| ((node.row, node.col), mark)));
        let count = |mark| shown.values().filter(|&&own| own == mark).count();
        assert!(count(Mark::Traversed) > 15 && count(Mark::Path) > 15, "{shown:?}");
        assert_eq!((count(Mark::Source), count(Mark::Destination)), (1, 1));
    }

    #[test]
    fn a_picture_is_drawn_again_only_when_it_changes() {
        let [first, second] = ["high-contrast", "paper-day"].map(|name| crate::gui::themes::bundled(name).unwrap());
        let area = Rect::from_min_size(Pos2::ZERO, vec2(100.0, 61.0));
        let mut kept = Kept::new(&first, area, 1.0);
        let mesh = Arc::as_ptr(&kept.mesh);
        kept.put(&first, area, 1.0);
        kept.put(&first, area.translate(vec2(5.0, 7.0)), 1.0);
        assert_eq!(Arc::as_ptr(&kept.mesh), mesh);
        assert_eq!(kept.mesh.calc_bounds().center(), Kept::new(&first, kept.area, 1.0).mesh.calc_bounds().center());

        kept.put(&second, area, 1.0);
        assert_ne!(kept.mesh.vertices[0].color, Kept::new(&first, area, 1.0).mesh.vertices[0].color);
        assert_eq!(kept.mesh.vertices[0].color, Kept::new(&second, area, 1.0).mesh.vertices[0].color);
        assert!(area.expand(0.5).contains_rect(kept.mesh.calc_bounds()), "{:?}", kept.mesh.calc_bounds());
    }
}
