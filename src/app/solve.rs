use crate::app::common::{get_colors, set_screen_size};
use crate::cli::{AmazeingArgs, AmazeingContext, EffectOptions, SolveArgs, SolveCoordinate};
use crate::maze::{Maze, Node, NodeFactory, OPEN};
use crate::render::display_loop::{solve_loop, solve_simulation_loop};
use crate::render::helper::load_maze_from_file;
use crate::render::scene::MazeScene;

pub(super) async fn run(global: &AmazeingArgs, args: SolveArgs) {
    let maze = load_maze_from_file(args.maze.as_path());
    let start = resolve_node(&maze, args.start, "--start").unwrap_or_else(|error| error.exit());
    let end = resolve_node(&maze, args.end, "--end").unwrap_or_else(|error| error.exit());
    let mut context = AmazeingContext::solve_context(
        maze,
        (args.procedure, args.heuristic_function.heuristic()),
        (global.zoom, args.fps, global.show_perimeter),
        EffectOptions::from_args(&args.effect),
    );
    context.all_paths = args.all_paths;
    context.max_paths = args.max_paths as usize;

    let mut scene = MazeScene::new_from_maze(
        context.maze.as_ref().expect("solve context always includes maze"),
        &context,
        &get_colors(context.rows, context.cols, global.colors.as_ref()),
    );

    set_screen_size(scene.wh);
    if args.verbose {
        solve_simulation_loop(&mut scene, start, end).await
    } else {
        solve_loop(&mut scene, start, end).await
    }
}

fn resolve_node(maze: &Maze, coordinate: Option<SolveCoordinate>, flag: &str) -> Result<Option<Node>, clap::Error> {
    let Some(coordinate) = coordinate else {
        return Ok(None);
    };
    let node = NodeFactory::new(maze.rows(), maze.cols())
        .at(coordinate.row, coordinate.col)
        .ok_or_else(|| {
            clap::Error::raw(
                clap::error::ErrorKind::ValueValidation,
                format!(
                    "{flag} {},{} is outside the {}x{} maze",
                    coordinate.row,
                    coordinate.col,
                    maze.rows(),
                    maze.cols()
                ),
            )
        })?;
    if maze[node] != OPEN {
        return Err(clap::Error::raw(
            clap::error::ErrorKind::ValueValidation,
            format!("{flag} {},{} is not an open cell", coordinate.row, coordinate.col),
        ));
    }
    Ok(Some(node))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, UnitShape, VOID};

    #[test]
    fn endpoints_must_be_open_and_inside_maze() {
        let mut maze = Maze::new(UnitShape::Square, 2, 3, OPEN);
        let factory = NodeFactory::new(2, 3);
        maze[factory.at(0, 1).unwrap()] = BLOCK;
        maze[factory.at(1, 1).unwrap()] = VOID;
        assert_eq!(resolve_node(&maze, None, "--start").unwrap(), None);
        assert_eq!(resolve_node(&maze, Some(SolveCoordinate { row: 1, col: 2 }), "--start").unwrap(), factory.at(1, 2));
        for coordinate in [
            SolveCoordinate { row: 2, col: 0 },
            SolveCoordinate { row: 0, col: 3 },
            SolveCoordinate { row: 0, col: 1 },
            SolveCoordinate { row: 1, col: 1 },
        ] {
            let error = resolve_node(&maze, Some(coordinate), "--end").unwrap_err().to_string();
            assert!(error.contains("--end"));
        }
    }
}
