//! Snake: a short snake walks the maze to the food dropped on it, always to the closest. Clock-free; the
//! front end keeps the time.

use super::dispatch::{SolveOptions, solve_maze};
use super::reach::distances;
use crate::maze::living::Change;
use crate::maze::{Maze, Node, OPEN};
use std::collections::VecDeque;

/// The most food on the maze at once.
pub(crate) const MAX_FOOD: usize = 10;
/// How long a new snake is, its head counted.
pub(super) const START_LENGTH: usize = 3;

/// Why food cannot go on a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// A wall, or no cell at all.
    NotOpen,
    /// Food is there already.
    Taken,
    /// [`MAX_FOOD`] are on the maze.
    Full,
}

#[derive(Debug, Clone)]
pub(crate) struct Snake {
    /// The head first.
    body: VecDeque<Node>,
    foods: Vec<Node>,
    /// Food no route reaches from the head, as last looked.
    stranded: Vec<Node>,
    /// From the head to the food it heads for, both included; empty while idle.
    route: Vec<Node>,
    /// The way on from the food headed for through the rest, nearest next; none until asked.
    rest: Option<Vec<Vec<Node>>>,
    /// How long the snake may grow.
    max_len: usize,
    pub(crate) eaten: usize,
    pub(crate) steps: usize,
}

impl Snake {
    /// A short snake curled on `start`, growing to at most `max_len` cells.
    pub(crate) fn new(start: Node, max_len: usize) -> Self {
        Self {
            body: std::iter::repeat_n(start, START_LENGTH).collect(),
            foods: vec![],
            stranded: vec![],
            route: vec![],
            rest: None,
            max_len: max_len.max(START_LENGTH),
            eaten: 0,
            steps: 0,
        }
    }

    pub(crate) fn head(&self) -> Node {
        self.body[0]
    }

    /// Every cell of the body, the head first; a curled body repeats cells.
    pub(crate) fn body(&self) -> impl Iterator<Item = Node> + '_ {
        self.body.iter().copied()
    }

    pub(crate) fn foods(&self) -> &[Node] {
        &self.foods
    }

    /// Food no route reaches.
    pub(crate) fn stranded(&self) -> &[Node] {
        &self.stranded
    }

    /// The way from the head to the food it heads for.
    pub(crate) fn route(&self) -> &[Node] {
        &self.route
    }

    pub(crate) fn moving(&self) -> bool {
        self.route.len() > 1
    }

    pub(crate) fn set_max_len(&mut self, max_len: usize) {
        self.max_len = max_len.max(START_LENGTH);
        self.body.truncate(self.max_len);
    }

    /// Drops food on `cell` and heads for the closest food from where the head is now.
    pub(crate) fn drop_food(&mut self, maze: &Maze, cell: Node, options: &SolveOptions) -> Result<(), Refusal> {
        let cell = maze.own(cell);
        if maze[cell] != OPEN {
            return Err(Refusal::NotOpen);
        }
        if self.foods.contains(&cell) {
            return Err(Refusal::Taken);
        }
        if self.foods.len() >= MAX_FOOD {
            return Err(Refusal::Full);
        }
        self.foods.push(cell);
        self.retarget(maze, options);
        Ok(())
    }

    /// Drops food on a cell picked by `pick` among the open cells the head can reach, food and the head left
    /// out.
    pub(crate) fn drop_random(&mut self, maze: &Maze, options: &SolveOptions, pick: u64) -> Result<Node, Refusal> {
        if self.foods.len() >= MAX_FOOD {
            return Err(Refusal::Full);
        }
        let head = self.head();
        let reach = distances(maze, head);
        let cols = maze.cols();
        let cells: Vec<Node> = (0..maze.rows())
            .flat_map(|row| (0..cols).map(move |col| (row, col)))
            .filter(|&(row, col)| reach[row * cols + col].is_some())
            .filter_map(|(row, col)| maze.factory().at(row, col))
            .filter(|&node| node != head && !self.foods.contains(&node))
            .collect();
        if cells.is_empty() {
            return Err(Refusal::Taken);
        }
        let cell = cells[(pick % cells.len() as u64) as usize];
        self.drop_food(maze, cell, options)?;
        Ok(cell)
    }

    pub(crate) fn clear_food(&mut self) {
        self.foods.clear();
        self.stranded.clear();
        self.route.clear();
        self.rest = None;
    }

    /// The route of `options`' solver from `from` to `to`, if it finds one.
    fn route_between(maze: &Maze, from: Node, to: Node, options: &SolveOptions) -> Option<Vec<Node>> {
        if from == to {
            return Some(vec![from]);
        }
        let route = solve_maze(maze, from, to, options);
        (route.first() == Some(&from) && route.last() == Some(&to)).then_some(route)
    }

    /// The closest of `foods` from `from` by the solver's route, ties to the first dropped.
    fn closest(maze: &Maze, from: Node, foods: &[Node], options: &SolveOptions) -> (Option<Vec<Node>>, Vec<Node>) {
        let mut stranded = vec![];
        let mut best: Option<Vec<Node>> = None;
        for &food in foods {
            match Self::route_between(maze, from, food, options) {
                Some(route) if best.as_ref().is_none_or(|best| route.len() < best.len()) => best = Some(route),
                Some(_) => {}
                None => stranded.push(food),
            }
        }
        (best, stranded)
    }

    /// Heads for the closest food from the head; eats any under the head first.
    pub(crate) fn retarget(&mut self, maze: &Maze, options: &SolveOptions) {
        self.eat_under_head();
        let (route, stranded) = Self::closest(maze, self.head(), &self.foods, options);
        self.route = route.unwrap_or_default();
        self.stranded = stranded;
        self.rest = None;
    }

    /// Takes in `changes` just made to `maze`, whose rooms are all joined with one way between any two: a way stands until
    /// one of its cells closes, so only then is it planned again.
    pub(crate) fn changed(&mut self, maze: &Maze, changes: &[Change], options: &SolveOptions) {
        let cut = |way: &[Node]| way.iter().any(|node| changes.iter().any(|change| change.closed == *node));
        // A solver that found no way to some food may find one now.
        if cut(&self.route) || !self.stranded.is_empty() {
            self.retarget(maze, options);
        } else if self.rest.as_ref().is_some_and(|rest| rest.iter().any(|leg| cut(leg))) {
            self.rest = None;
        }
    }

    fn eat_under_head(&mut self) -> bool {
        let head = self.head();
        let before = self.foods.len();
        self.foods.retain(|&food| food != head);
        let eaten = before - self.foods.len();
        self.eaten += eaten;
        // The tail stays put while the snake grows.
        for _ in 0..eaten {
            if self.body.len() < self.max_len {
                self.body.push_back(*self.body.back().expect("a snake has a head"));
            }
        }
        eaten > 0
    }

    /// The snake one cell along its route, leaving this one as it was: none while idle.
    pub(crate) fn stepped(&self, maze: &Maze, options: &SolveOptions) -> Option<Self> {
        let mut next = self.clone();
        next.step(maze, options).then_some(next)
    }

    /// One cell along the route; eats food stepped on and then heads for the next. False while idle.
    pub(super) fn step(&mut self, maze: &Maze, options: &SolveOptions) -> bool {
        if !self.moving() {
            return false;
        }
        let next = self.route[1];
        self.route.remove(0);
        self.body.push_front(next);
        self.body.pop_back();
        self.steps += 1;
        if self.eat_under_head() {
            self.retarget(maze, options);
        }
        true
    }

    /// Every leg of the walk through all reachable food, nearest next: the route first.
    pub(crate) fn chain(&mut self, maze: &Maze, options: &SolveOptions) -> Vec<Vec<Node>> {
        let Some(target) = self.route.last().copied() else {
            return vec![];
        };
        let rest = self.rest.get_or_insert_with(|| {
            let mut left: Vec<Node> = self
                .foods
                .iter()
                .copied()
                .filter(|food| *food != target && !self.stranded.contains(food))
                .collect();
            let mut legs = vec![];
            let mut from = target;
            while let (Some(leg), _) = Self::closest(maze, from, &left, options) {
                from = *leg.last().expect("a route ends at its food");
                left.retain(|&food| food != from);
                legs.push(leg);
            }
            legs
        });
        std::iter::once(self.route.clone()).chain(rest.iter().cloned()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GenerateOptions, GeneratorKind, SolverKind, blank_maze, generate_maze, start_cell};

    use crate::maze::{BLOCK, NodeFactory, UnitShape};
    use clap::ValueEnum;

    fn options(solver: SolverKind) -> SolveOptions {
        SolveOptions {
            solver,
            max_paths: 1,
            ..Default::default()
        }
    }

    /// One row of seven open cells, and a closed one below its middle.
    fn corridor() -> (Maze, NodeFactory) {
        let mut maze = Maze::new(UnitShape::Square, 2, 7, BLOCK);
        let f = NodeFactory::new(2, 7);
        for col in 0..7 {
            maze[f.at(0, col).unwrap()] = OPEN;
        }
        (maze, f)
    }

    fn walk(snake: &mut Snake, maze: &Maze, options: &SolveOptions) {
        while snake.step(maze, options) {}
    }

    #[test]
    fn the_snake_heads_for_the_closest_food_and_grows_as_it_eats() {
        let (maze, f) = corridor();
        let options = options(SolverKind::Bfs);
        let mut snake = Snake::new(f.at(0, 3).unwrap(), 4);
        assert!(!snake.moving());
        snake.drop_food(&maze, f.at(0, 0).unwrap(), &options).unwrap();
        assert_eq!(snake.route().last(), f.at(0, 0).as_ref());
        snake.drop_food(&maze, f.at(0, 5).unwrap(), &options).unwrap();
        assert_eq!(snake.route().last(), f.at(0, 5).as_ref(), "the nearer food wins at once");
        walk(&mut snake, &maze, &options);
        assert_eq!((snake.eaten, snake.steps), (2, 2 + 5));
        assert_eq!(snake.head(), f.at(0, 0).unwrap());
        assert_eq!(snake.body().count(), 4, "grown to the most");
        assert!(snake.foods().is_empty() && !snake.moving());
    }

    #[test]
    fn food_is_refused_on_walls_on_food_and_past_ten() {
        let (maze, f) = corridor();
        let options = options(SolverKind::Bfs);
        let mut snake = Snake::new(f.at(0, 0).unwrap(), 20);
        assert_eq!(snake.drop_food(&maze, f.at(1, 3).unwrap(), &options), Err(Refusal::NotOpen));
        snake.drop_food(&maze, f.at(0, 6).unwrap(), &options).unwrap();
        assert_eq!(snake.drop_food(&maze, f.at(0, 6).unwrap(), &options), Err(Refusal::Taken));

        let maze = Maze::new(UnitShape::Square, 3, 5, OPEN);
        let f = NodeFactory::new(3, 5);
        let mut snake = Snake::new(f.at(0, 0).unwrap(), 20);
        for index in 1..=MAX_FOOD {
            snake.drop_food(&maze, f.at(index / 5, index % 5).unwrap(), &options).unwrap();
        }
        assert_eq!(snake.drop_food(&maze, f.at(2, 4).unwrap(), &options), Err(Refusal::Full));
    }

    #[test]
    fn random_food_lands_where_the_head_can_reach() {
        let (mut maze, f) = corridor();
        maze[f.at(0, 4).unwrap()] = BLOCK;
        let options = options(SolverKind::Bfs);
        let mut snake = Snake::new(f.at(0, 0).unwrap(), 20);
        for pick in 0..3 {
            let cell = snake.drop_random(&maze, &options, pick).unwrap();
            assert!((1..4).contains(&cell.col) && cell.row == 0, "{cell:?}");
        }
        assert_eq!(snake.drop_random(&maze, &options, 7), Err(Refusal::Taken), "no cell left");
    }

    #[test]
    fn food_out_of_reach_is_kept_aside() {
        let (mut maze, f) = corridor();
        maze[f.at(0, 4).unwrap()] = BLOCK;
        let options = options(SolverKind::Bfs);
        let mut snake = Snake::new(f.at(0, 0).unwrap(), 20);
        snake.drop_food(&maze, f.at(0, 6).unwrap(), &options).unwrap();
        assert_eq!(snake.stranded(), &[f.at(0, 6).unwrap()]);
        assert!(!snake.moving());
        snake.drop_food(&maze, f.at(0, 2).unwrap(), &options).unwrap();
        walk(&mut snake, &maze, &options);
        assert_eq!((snake.eaten, snake.foods().len()), (1, 1));
    }

    #[test]
    fn the_chain_runs_through_every_food_nearest_next() {
        let (maze, f) = corridor();
        let options = options(SolverKind::Bfs);
        let mut snake = Snake::new(f.at(0, 2).unwrap(), 20);
        for col in [0, 6, 5] {
            snake.drop_food(&maze, f.at(0, col).unwrap(), &options).unwrap();
        }
        let ends: Vec<_> = snake.chain(&maze, &options).iter().map(|leg| leg.last().unwrap().col).collect();
        assert_eq!(ends, [0, 5, 6]);
        snake.step(&maze, &options);
        assert_eq!(snake.chain(&maze, &options).len(), 3, "the rest is kept while walking");
    }

    /// Each shape with loops, and a wrapped, a stacked and a woven square maze.
    fn mazes() -> Vec<(String, Maze, Node)> {
        use crate::engine::{stacked_blank, wrapped_blank};
        use crate::maze::Wrap;
        let plain = UnitShape::ALL
            .into_iter()
            .chain([UnitShape::Voronoi(5)])
            .map(|shape| (shape.to_string(), blank_maze(shape, 8, 9, 1.0), 0));
        let square = UnitShape::Square;
        let more = [
            ("wrapped".to_owned(), wrapped_blank(square, 8, 9, Wrap::Both, 1.0).unwrap(), 0),
            ("stacked".to_owned(), stacked_blank(square, 8, 9, Wrap::None, 2, 1.0).unwrap(), 0),
            ("woven".to_owned(), blank_maze(square, 9, 9, 1.0), 60),
        ];
        plain
            .chain(more)
            .map(|(name, mut maze, weave)| {
                let start = start_cell(&maze).unwrap();
                let generate = GenerateOptions {
                    generator: GeneratorKind::Dfs,
                    max_extra_cycles: 3,
                    weave,
                    seed: 5,
                    ..Default::default()
                };
                generate_maze(&mut maze, &[start], None, &generate);
                (name, maze, start)
            })
            .collect()
    }

    #[test]
    fn every_shape_and_solver_feeds_the_snake() {
        for (name, maze, start) in mazes() {
            let start = maze.own(start);
            let far = crate::engine::farthest_from(&maze, start).unwrap();
            for &solver in SolverKind::value_variants() {
                let options = options(solver);
                let mut snake = Snake::new(start, 20);
                snake.drop_food(&maze, far, &options).unwrap();
                let mut guard = 0;
                while snake.step(&maze, &options) {
                    guard += 1;
                    assert!(guard < 100_000, "{name} {solver:?}");
                }
                // Only walkers that wander or follow a wall give up, around loops; the food is then kept aside.
                use crate::engine::catalog::Walk;
                if snake.eaten == 0 {
                    assert!(matches!(solver.row().walk, Walk::Wander | Walk::FollowWall), "{name} {solver:?}");
                    assert_eq!(snake.stranded(), [maze.own(far)], "{name} {solver:?}");
                }
            }
        }
    }

    #[test]
    fn a_snake_feeds_in_a_maze_that_keeps_changing() {
        use crate::engine::Changing;
        for seed in 1..=20 {
            for (length, rate) in [(3, 1.0), (3, 30.0), (200, 1.0), (200, 30.0)] {
                let mut maze = Maze::new(UnitShape::Square, 15, 15, BLOCK);
                let start = maze.factory().at(0, 0).unwrap();
                let generate = GenerateOptions {
                    generator: GeneratorKind::Wilson,
                    seed,
                    ..Default::default()
                };
                generate_maze(&mut maze, &[start], None, &generate);
                let options = options(SolverKind::Bfs);
                let mut snake = Snake::new(start, length);
                let mut changing = Changing::of(&maze, start, seed).unwrap();
                let mut pick = u64::from(seed);
                for _ in 0..500 {
                    pick = pick.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                    if snake.foods().len() < 5 {
                        snake.drop_random(&maze, &options, pick >> 32).unwrap();
                    }
                    let keep: Vec<Node> = snake.body().chain(snake.foods().iter().copied()).collect();
                    let changes = changing.pass(&keep, 0.2, rate);
                    for change in &changes {
                        (maze[change.opened], maze[change.closed]) = (OPEN, BLOCK);
                    }
                    let route = snake.route().to_vec();
                    snake.changed(&maze, &changes, &options);
                    if !route.iter().any(|&node| maze[node] == BLOCK) && changes.len() == 1 {
                        assert_eq!(snake.route(), route, "a way that still stands is kept");
                    }
                    assert!(keep.iter().all(|&node| maze[node] == OPEN));
                    assert!(snake.route().iter().all(|&node| maze[node] == OPEN));
                    assert_eq!(snake.stranded(), [], "every room can be reached");
                    let head = snake.head();
                    assert!(snake.step(&maze, &options));
                    assert!(maze.linked(head).any(|next| next == snake.head()));
                }
                assert!(snake.eaten > 5 && changing.changed, "seed {seed}, length {length}, rate {rate}");
            }
        }
    }
}
