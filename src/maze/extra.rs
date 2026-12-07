//! Solvers added after the first twenty: the wave method of Lee, iterative deepening, a search
//! that jumps along corridors, a search from both ends that follows the heuristic, and a colony
//! of ants.
//!
//! They live with the other solvers in [`super::solver`], by family; this module keeps their old paths.

pub use super::solver::{
    ant_colony, ant_colony_stream, iterative_deepening, iterative_deepening_stream, jump_search, jump_search_stream,
    lee, lee_stream, swarm, swarm_stream,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::heuristics::{dijkstra_heuristic, manhattan_heuristic};
    use crate::maze::{BLOCK, Maze, Node, NodeFactory, OPEN, Trace, UnitShape};

    /// An open square grid with a wall across the middle that leaves one gap.
    fn walled(gap: Option<usize>) -> (Maze, Node, Node) {
        let mut maze = Maze::new(UnitShape::Square, 7, 7, OPEN);
        let factory = NodeFactory::new(7, 7);
        for col in 0..7 {
            if Some(col) != gap {
                maze[factory.at(3, col).unwrap()] = BLOCK;
            }
        }
        (maze, factory.at(0, 0).unwrap(), factory.at(6, 6).unwrap())
    }

    fn check(maze: &Maze, path: &[Node], source: Node, destination: Node, case: &str) {
        assert_eq!((path.first(), path.last()), (Some(&source), Some(&destination)), "{case}");
        for pair in path.windows(2) {
            assert!(pair[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == pair[1]), "{case}");
        }
    }

    #[test]
    fn every_form_gives_the_same_route_and_a_streamed_one_shows_steps() {
        let (maze, source, destination) = walled(Some(5));
        let mut emitted = 0;
        let mut count = |_: Trace| emitted += 1;
        let heu = manhattan_heuristic;
        let routes = [
            ("lee", lee(&maze, source, destination, &mut None), lee_stream(&maze, source, destination, &mut count)),
            (
                "iterative deepening",
                iterative_deepening(&maze, source, destination, &mut None),
                iterative_deepening_stream(&maze, source, destination, &mut |_| {}),
            ),
            (
                "jump search",
                jump_search(&maze, source, destination, heu, &mut None),
                jump_search_stream(&maze, source, destination, heu, &mut |_| {}),
            ),
            (
                "swarm",
                swarm(&maze, source, destination, heu, &mut None),
                swarm_stream(&maze, source, destination, heu, &mut |_| {}),
            ),
            (
                "ant colony",
                ant_colony(&maze, source, destination, &mut None),
                ant_colony_stream(&maze, source, destination, &mut |_| {}),
            ),
        ];
        for (name, plain, streamed) in routes {
            assert_eq!(plain, streamed, "{name}");
            check(&maze, &plain, source, destination, name);
        }
        assert!(emitted > 0, "lee shows its waves");
    }

    #[test]
    fn no_solver_claims_a_route_through_a_closed_wall() {
        let (maze, source, destination) = walled(None);
        let heu = dijkstra_heuristic;
        assert!(lee(&maze, source, destination, &mut None).is_empty());
        assert!(iterative_deepening(&maze, source, destination, &mut None).is_empty());
        assert!(jump_search(&maze, source, destination, heu, &mut None).is_empty());
        assert!(swarm(&maze, source, destination, heu, &mut None).is_empty());
        assert!(ant_colony(&maze, source, destination, &mut None).is_empty());
    }

    #[test]
    fn a_route_from_a_cell_to_itself_is_that_cell() {
        let (maze, source, _) = walled(Some(0));
        for path in [
            lee(&maze, source, source, &mut None),
            jump_search(&maze, source, source, dijkstra_heuristic, &mut None),
            swarm(&maze, source, source, dijkstra_heuristic, &mut None),
            iterative_deepening(&maze, source, source, &mut None),
        ] {
            assert_eq!(path, vec![source]);
        }
    }

    #[test]
    fn the_shortest_searches_agree_on_length_with_a_gap_in_the_wall() {
        for gap in 0..7 {
            let (maze, source, destination) = walled(Some(gap));
            let shortest = lee(&maze, source, destination, &mut None).len();
            assert_eq!(iterative_deepening(&maze, source, destination, &mut None).len(), shortest, "gap {gap}");
            let jumped = jump_search(&maze, source, destination, dijkstra_heuristic, &mut None);
            assert_eq!(jumped.len(), shortest, "gap {gap}");
        }
    }
}
