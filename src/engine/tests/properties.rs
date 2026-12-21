//! Any order of the same steps keeps what the engine promises: a generation polled in any batches makes the maze
//! it makes in one go, and a player moved at random stays on open ground of the maze.

use super::*;
use crate::engine::{Generation, Move, Play, Progress};
use crate::maze::Random;

#[test]
fn a_generation_polled_in_any_batches_makes_the_maze_made_in_one_go() {
    let factory = NodeFactory::new(9, 9);
    let (source, destination) = (factory.at(4, 4).unwrap(), factory.at(8, 8).unwrap());
    let selection = Selection::new(Some(source), Some(destination));
    for shape in UnitShape::ALL {
        for &generator in GeneratorKind::value_variants() {
            let blank = Maze::new(shape, 9, 9, BLOCK);
            if generator.refusal(&blank, 1).is_some() {
                continue;
            }
            let options = generate_options(generator);
            let mut whole = blank.clone();
            generate_maze(&mut whole, &[source], Some(destination), &options);
            for seed in 0..3 {
                let case = format!("{shape} {generator} batches {seed}");
                let mut random = Random::new(seed);
                let mut run = Generation::default();
                assert!(run.start(blank.clone(), &selection, options), "{case}");
                let made = loop {
                    if random.below(8) == 0 {
                        run.toggle_pause();
                    }
                    match run.poll(1 + random.below(40), &selection).1 {
                        Progress::Running => {}
                        Progress::Finished(made) => break made,
                        Progress::Failed => panic!("{case}: failed"),
                    }
                };
                assert_eq!(made.maze.data, whole.data, "{case}");
                assert!(run.is_finished() && run.focus().is_none(), "{case}");
            }
        }
    }
}

#[test]
fn a_player_moved_at_random_stays_on_open_ground() {
    for shape in UnitShape::ALL {
        for seed in 0..4 {
            let (maze, start, goal) = looped(shape, seed, 9);
            if start == goal {
                continue;
            }
            let case = format!("{shape} seed {seed}");
            let mut play = Play::new(&maze, start, goal).expect(&case);
            let mut random = Random::new(seed);
            for _ in 0..400 {
                let before = play.position();
                let moved = match random.below(4) {
                    0 => play.play(&maze, Move::Toward(random.below(360) as f32 * std::f32::consts::TAU / 360.0)),
                    1 => play.play(&maze, Move::Climb),
                    2 => play.hint(&maze).is_some_and(|next| play.play(&maze, Move::To(next))),
                    _ => {
                        // Anywhere at all: only an open neighbour is a step.
                        let anywhere = maze.factory().at(random.below(maze.rows()), random.below(maze.cols()));
                        anywhere.is_some_and(|next| play.play(&maze, Move::To(next)))
                    }
                };
                let here = play.position();
                assert_eq!(maze[here], OPEN, "{case}");
                assert!(play.visited().any(|node| node == here), "{case}");
                if moved {
                    assert!(before.neighbours_open_iter(&maze, &shape).any(|n| n == here), "{case}");
                } else {
                    assert_eq!(here, before, "{case}");
                }
                assert_eq!(play.won(), here == maze.own(goal), "{case}");
                if play.won() {
                    assert!(!play.play(&maze, Move::To(before)), "{case}: nothing moves once won");
                    break;
                }
            }
        }
    }
}
