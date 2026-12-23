use crate::maze::{BLOCK, Maze, Node, OPEN, Random};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

pub(super) struct Components {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Components {
    pub(super) fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
        }
    }

    pub(super) fn root(&mut self, node: usize) -> usize {
        if self.parent[node] != node {
            self.parent[node] = self.root(self.parent[node]);
        }
        self.parent[node]
    }

    pub(super) fn union(&mut self, a: usize, b: usize) {
        let mut a = self.root(a);
        let mut b = self.root(b);
        if a == b {
            return;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
    }
}

/// The cells of a cheapest way from `source` to `destination` that stays inside the maze and off
/// `banned`, where an open cell is free and a wall costs one to open.
fn cheapest_way(maze: &Maze, source: Node, destination: Node, banned: &[Node]) -> Option<Vec<Node>> {
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = maze.factory();
    let index = |node: Node| node.row * cols + node.col;
    let mut cost = vec![usize::MAX; rows * cols];
    let mut from = vec![None; rows * cols];
    let mut closed = vec![false; rows * cols];
    banned.iter().for_each(|&node| closed[index(node)] = true);
    let mut queue = VecDeque::from([source]);
    cost[index(source)] = 0;
    while let Some(node) = queue.pop_front() {
        let neighbors = node
            .neighbours_open_iter(maze, &maze.unit_shape)
            .map(|next| (next, 0))
            .chain(node.neighbours_block_iter(maze, &maze.unit_shape).map(|next| (next, 1)));
        for (next, step) in neighbors {
            let total = cost[index(node)] + step;
            if !closed[index(next)] && total < cost[index(next)] {
                cost[index(next)] = total;
                from[index(next)] = Some((node.row, node.col));
                if step == 0 {
                    queue.push_front(next);
                } else {
                    queue.push_back(next);
                }
            }
        }
    }
    from[index(destination)]?;
    let mut way = vec![destination];
    while let Some((row, col)) = from[index(way[way.len() - 1])] {
        way.push(factory.at(row, col).expect("a cell on the way is within the maze"));
    }
    way.reverse();
    Some(way)
}

/// Opens whatever walls are needed to get from `source` to `destination`, and returns the way.
pub(crate) fn join(maze: &mut Maze, source: Node, destination: Node) -> Option<Vec<Node>> {
    maze[source] = OPEN;
    let way = cheapest_way(maze, source, destination, &[])?;
    way.iter().for_each(|&node| maze[node] = OPEN);
    Some(way)
}

/// Leaves exactly one route from `source` to `destination`, by walling up every cell that would
/// close a loop in their area. Other areas are left as they are.
fn one_route(maze: &mut Maze, source: Node, destination: Node) {
    if source == destination || join(maze, source, destination).is_none() {
        return;
    }
    // A shortest way touches itself nowhere, so it is a safe thing to grow from.
    let Some(way) = cheapest_way(maze, source, destination, &[]) else {
        return;
    };
    keep_tree(maze, way);
}

/// Joins `source` and up to two `others` in one area without loops: opens what walls that takes, then breaks each loop
/// it closed where that cuts off the least, which in a corridor is nothing.
pub(crate) fn one_tree(maze: &mut Maze, source: Node, others: &[Node]) {
    maze[source] = OPEN;
    // Loops from before, of which a generator may leave many.
    let before = reached(maze, source);
    keep_tree(maze, vec![source]);
    let mut ends = vec![source];
    rejoin(maze, &ends, None, &before);
    for &end in others {
        if ends.contains(&end) || join(maze, source, end).is_none() {
            continue;
        }
        ends.push(end);
        while let Some(round) = find_loop(maze, source) {
            let before = reached(maze, source);
            if let Some(node) = loosest(maze, &round, &ends) {
                maze[node] = BLOCK;
                rejoin(maze, &ends, Some(node), &before);
                continue;
            }
            // Three cells that touch each other and lead to an end each: the ends are led together somewhere else, and
            // the rest hung on that.
            let Some(tree) = led_together(maze, &ends) else { return };
            tree.iter().for_each(|&node| maze[node] = OPEN);
            keep_tree(maze, tree);
            rejoin(maze, &ends, None, &before);
        }
    }
}

/// Cells tried as the one where the ways to three ends part, nearest them first.
const HUBS: usize = 500;

/// Cells, open or not, that join `ends` without a loop: a way to each from one cell, touching no other way.
fn led_together(maze: &Maze, ends: &[Node]) -> Option<Vec<Node>> {
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let inside = |node: Node| {
        let open = node.neighbours_open_iter(maze, &maze.unit_shape);
        open.chain(node.neighbours_block_iter(maze, &maze.unit_shape))
    };
    // The cell before each cell on a shortest way from `start` through cells that are `free`.
    let spread = |start: Node, free: &dyn Fn(Node) -> bool, until: Option<Node>| {
        let mut before: Vec<Option<(Node, usize)>> = vec![None; maze.rows() * cols];
        before[index(start)] = Some((start, 0));
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front().filter(|&node| Some(node) != until) {
            let steps = before[index(node)].map_or(0, |(_, steps)| steps);
            for next in inside(node) {
                if before[index(next)].is_none() && free(next) {
                    before[index(next)] = Some((node, steps + 1));
                    queue.push_back(next);
                }
            }
        }
        before
    };
    let steps: Vec<_> = ends.iter().map(|&end| spread(end, &|_| true, None)).collect();
    let factory = maze.factory();
    let mut hubs: Vec<(usize, Node)> = (0..maze.rows() * cols)
        .filter_map(|at| {
            let far: Option<usize> = steps.iter().map(|steps| steps[at].map(|(_, steps)| steps)).sum();
            Some((far?, factory.at(at / cols, at % cols)?))
        })
        .collect();
    hubs.sort_by_key(|&(far, _)| far);
    hubs.into_iter().take(HUBS).find_map(|(_, hub)| {
        let mut cells = vec![hub];
        for &end in ends {
            if end == hub {
                continue;
            }
            let free = |node: Node| {
                let clear =
                    |other: Node| other == hub || other == end || !(cells.contains(&other) || ends.contains(&other));
                clear(node) && inside(node).all(clear)
            };
            let before = spread(hub, &free, Some(end));
            let mut way = vec![end];
            while way[way.len() - 1] != hub {
                way.push(before[index(way[way.len() - 1])]?.0);
            }
            way.pop();
            cells.extend(way);
        }
        Some(cells)
    })
}

/// Joins what the loss of `lost` cut off from the first of `ends` again: by the shortest way through other walls that
/// closes no loop, or through a wall whose loops can be broken in corridors. Walls up what cannot be. `before` is what
/// could be reached with it.
fn rejoin(maze: &mut Maze, ends: &[Node], lost: Option<Node>, before: &[bool]) {
    let source = ends[0];
    let (cols, factory) = (maze.cols(), maze.factory());
    let index = |node: Node| node.row * cols + node.col;
    let apart = |maze: &Maze| -> Option<Vec<bool>> {
        let after = reached(maze, source);
        let cut = |(at, was): (usize, &bool)| *was && !after[at] && lost.is_none_or(|node| index(node) != at);
        before.iter().enumerate().any(cut).then_some(after)
    };
    while let Some(after) = apart(maze) {
        let Some(way) = way_back(maze, lost, before, &after) else {
            if let Some(linked) = linked(maze, ends, lost, before, &after) {
                *maze = linked;
                continue;
            }
            for at in (0..before.len()).filter(|&at| before[at] && !after[at]) {
                maze.data[at / cols][at % cols] = BLOCK;
            }
            return;
        };
        for at in way {
            let node = factory.at(at / cols, at % cols).expect("a wall of the maze");
            debug_assert!(index(node) == at && maze[node] == BLOCK);
            maze[node] = OPEN;
        }
    }
}

/// The fewest walls, by number, that lead from what was cut off, in `before` but not in `after`, to what was not: the
/// first touches one cell of the one, the last one cell of the other, and none touches another open cell.
fn way_back(maze: &Maze, lost: Option<Node>, before: &[bool], after: &[bool]) -> Option<Vec<usize>> {
    let (cols, factory) = (maze.cols(), maze.factory());
    let index = |node: Node| node.row * cols + node.col;
    // Cells touched of what was cut off and of the rest; none for a wall that touches others, or is no wall.
    let touched = |wall: Node| -> Option<(usize, usize)> {
        if lost == Some(wall) || maze[wall] != BLOCK {
            return None;
        }
        let mut count = (0, 0);
        for open in wall.neighbours_open_iter(maze, &maze.unit_shape).map(index) {
            match (before[open], after[open]) {
                (true, false) => count.0 += 1,
                (true, true) => count.1 += 1,
                _ => return None,
            }
        }
        Some(count)
    };
    let mut from: Vec<Option<usize>> = vec![None; before.len()];
    let mut queue = VecDeque::new();
    for wall in (0..before.len()).filter_map(|at| factory.at(at / cols, at % cols)) {
        let at = index(wall);
        match touched(wall) {
            Some((1, 1)) => return Some(vec![at]),
            Some((1, 0)) => {
                from[at] = Some(at);
                queue.push_back(wall);
            }
            _ => {}
        }
    }
    while let Some(wall) = queue.pop_front() {
        for next in wall.neighbours_block_iter(maze, &maze.unit_shape) {
            let at = index(next);
            let joins = match touched(next) {
                Some((0, rest)) if rest < 2 && from[at].is_none() => rest == 1,
                _ => continue,
            };
            from[at] = Some(index(wall));
            if joins {
                let mut way = vec![at];
                while let Some(back) = from[way[way.len() - 1]].filter(|back| *back != way[way.len() - 1]) {
                    way.push(back);
                }
                return Some(way);
            }
            queue.push_back(next);
        }
    }
    None
}

/// Walls tried between what was cut off and the rest.
const LINKS: usize = 200;

/// The maze with a wall opened between what was cut off, in `before` but not in `after`, and what was not, if every
/// loop that closes can be broken in a corridor, where nothing hangs.
fn linked(maze: &Maze, ends: &[Node], lost: Option<Node>, before: &[bool], after: &[bool]) -> Option<Maze> {
    let (cols, factory) = (maze.cols(), maze.factory());
    let touches = |wall: Node, kept: bool| {
        wall.neighbours_open_iter(maze, &maze.unit_shape)
            .map(|open| open.row * cols + open.col)
            .any(|open| before[open] && after[open] == kept)
    };
    (0..before.len())
        .filter_map(|at| factory.at(at / cols, at % cols))
        .filter(|&wall| maze[wall] == BLOCK && lost != Some(wall) && touches(wall, true) && touches(wall, false))
        .take(LINKS)
        .find_map(|wall| {
            let mut linked = maze.clone();
            linked[wall] = OPEN;
            while let Some(round) = find_loop(&linked, ends[0]) {
                let corridor = round.into_iter().find(|node| {
                    *node != wall
                        && !ends.contains(node)
                        && node.neighbours_open_iter(&linked, &linked.unit_shape).count() == 2
                })?;
                linked[corridor] = BLOCK;
            }
            Some(linked)
        })
}

/// The cell of the loop `round` whose loss cuts off the fewest cells and none of `ends`.
fn loosest(maze: &mut Maze, round: &[Node], ends: &[Node]) -> Option<Node> {
    let free = || round.iter().copied().filter(|node| !ends.contains(node));
    let corridor = free().find(|node| node.neighbours_open_iter(maze, &maze.unit_shape).count() == 2);
    if corridor.is_some() {
        return corridor;
    }
    let mut best = None;
    for node in free() {
        maze[node] = BLOCK;
        let left = reached(maze, ends[0]);
        maze[node] = OPEN;
        let count = left.iter().filter(|&&is| is).count();
        if ends.iter().all(|end| left[end.row * maze.cols() + end.col]) && best.is_none_or(|(most, _)| count > most) {
            best = Some((count, node));
        }
    }
    best.map(|(_, node)| node)
}

/// Which cells can be reached from `source`, row by row.
fn reached(maze: &Maze, source: Node) -> Vec<bool> {
    let index = |node: Node| node.row * maze.cols() + node.col;
    let mut seen = vec![false; maze.rows() * maze.cols()];
    seen[index(source)] = true;
    let mut stack = vec![source];
    while let Some(node) = stack.pop() {
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if !std::mem::replace(&mut seen[index(next)], true) {
                stack.push(next);
            }
        }
    }
    seen
}

/// The cells of a loop that can be reached from `source`, if there is one.
fn find_loop(maze: &Maze, source: Node) -> Option<Vec<Node>> {
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut from: Vec<Option<(Node, usize)>> = vec![None; maze.rows() * cols];
    from[index(source)] = Some((source, 0));
    let mut queue = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        let (parent, steps) = from[index(node)].expect("a queued cell was reached");
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            let Some((_, there)) = from[index(next)] else {
                from[index(next)] = Some((node, steps + 1));
                queue.push_back(next);
                continue;
            };
            if next == parent {
                continue;
            }
            // Back along both ways to where they part.
            let (mut a, mut b) = ((node, steps), (next, there));
            let mut round = vec![a.0, b.0];
            while a.0 != b.0 {
                let farther = if a.1 >= b.1 { &mut a } else { &mut b };
                let (back, _) = from[index(farther.0)].expect("the way back was reached");
                *farther = (back, farther.1 - 1);
                round.push(back);
            }
            return Some(round);
        }
    }
    None
}

/// Keeps the open cells that can be reached from `way`, which has no loops, without closing one; walls up the rest
/// of its area.
fn keep_tree(maze: &mut Maze, way: Vec<Node>) {
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut kept = vec![false; maze.rows() * cols];
    let mut seen = kept.clone();
    way.iter().for_each(|&node| {
        kept[index(node)] = true;
        seen[index(node)] = true;
    });
    let mut queue = VecDeque::from(way);
    let mut loops = vec![];
    while let Some(node) = queue.pop_front() {
        for next in node.neighbours_open(maze, &maze.unit_shape) {
            if kept[index(next)] {
                continue;
            }
            let beside = next
                .neighbours_open_iter(maze, &maze.unit_shape)
                .filter(|&other| kept[index(other)])
                .count();
            if beside == 1 {
                kept[index(next)] = true;
                queue.push_back(next);
            } else if !seen[index(next)] {
                loops.push(next);
            }
            seen[index(next)] = true;
        }
    }
    // Cells reached only through a walled cell are cut off, so they are walled too.
    while let Some(node) = loops.pop() {
        if kept[index(node)] || maze[node] != OPEN {
            continue;
        }
        let beyond = node.neighbours_open(maze, &maze.unit_shape);
        maze[node] = BLOCK;
        loops.extend(beyond.into_iter().filter(|&next| !kept[index(next)]));
    }
}

/// How many walls are tried when looking for further routes, which bounds the time on big mazes.
const ROUTE_TRIES: usize = 300;
/// Steps after which counting routes gives up and calls them too many.
const COUNT_BUDGET: usize = 200_000;

/// Counts the routes from `source` to `destination` that visit no cell twice, up to `cap`.
pub(crate) fn count_routes(maze: &Maze, source: Node, destination: Node, cap: usize) -> usize {
    walk_routes(maze, source, destination, cap, |_| {})
}

/// The cells on any route from `source` to `destination` that visits no cell twice: with a link
/// from the goal back to the start, these are the cells that share a block (a part with no single
/// cell whose loss splits it) with both ends. Empty when the ends are not joined.
pub(super) fn route_area(maze: &Maze, source: Node, destination: Node) -> Vec<bool> {
    let (rows, cols) = (maze.rows(), maze.cols());
    let index = |node: Node| node.row * cols + node.col;
    let mut area = vec![false; rows * cols];
    if source == destination {
        area[index(source)] = true;
        return area;
    }
    let ways = |node: Node| -> Vec<Node> {
        let mut ways: Vec<Node> = node.neighbours_open_iter(maze, &maze.unit_shape).collect();
        // The link back that makes every route part of a loop.
        if node == source {
            ways.push(destination);
        } else if node == destination {
            ways.push(source);
        }
        ways
    };
    let mut order = vec![0usize; rows * cols];
    let mut low = vec![0usize; rows * cols];
    let mut count = 1;
    let mut cells = vec![source];
    order[index(source)] = count;
    low[index(source)] = count;
    // Each frame: the cell, the cell it came from, and the ways left to try.
    let mut stack = vec![(source, None, ways(source))];
    while let Some((node, parent, next)) = stack.last_mut() {
        let (node, parent) = (*node, *parent);
        if let Some(next) = next.pop() {
            let at = index(next);
            if order[at] == 0 {
                count += 1;
                (order[at], low[at]) = (count, count);
                cells.push(next);
                stack.push((next, Some(node), ways(next)));
            } else if Some(next) != parent {
                low[index(node)] = low[index(node)].min(order[at]);
            }
            continue;
        }
        stack.pop();
        let Some(parent) = parent else { continue };
        low[index(parent)] = low[index(parent)].min(low[index(node)]);
        if low[index(node)] >= order[index(parent)] {
            // A block ends here: the cells above `node` on the way, `node`, and `parent`.
            let start = cells.iter().rposition(|&cell| cell == node).expect("node is on the way");
            let block: Vec<Node> = cells.drain(start..).chain([parent]).collect();
            if block.contains(&source) && block.contains(&destination) {
                block.iter().for_each(|&cell| area[index(cell)] = true);
                return area;
            }
        }
    }
    area
}

/// The cells on any route from `source` to `destination` that visits no cell twice, or none when
/// there are `cap` routes or more, or too many to walk.
fn route_cells(maze: &Maze, source: Node, destination: Node, cap: usize) -> Option<Vec<bool>> {
    (count_routes(maze, source, destination, cap) < cap).then(|| route_area(maze, source, destination))
}

/// Walks the routes from `source` to `destination` that visit no cell twice, handing each to
/// `found`, up to `cap`; returns how many there were, or `cap` when there are more or too many to walk.
fn walk_routes(maze: &Maze, source: Node, destination: Node, cap: usize, mut each: impl FnMut(&[Node])) -> usize {
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    // Only cells that lie on some route are walked, so loops hanging off the routes cost nothing.
    let area = route_area(maze, source, destination);
    if !area[index(source)] {
        return 0;
    }
    let dropped: Vec<bool> = area.iter().map(|on| !on).collect();
    let rows = maze.rows();
    let ways = |node: Node, on_way: &[bool]| -> Vec<Node> {
        node.neighbours_open_iter(maze, &maze.unit_shape)
            .filter(|&next| !dropped[index(next)] && !on_way[index(next)])
            .collect()
    };
    let mut on_way = vec![false; rows * cols];
    on_way[index(source)] = true;
    let mut stack = vec![(source, ways(source, &on_way))];
    let (mut found, mut work) = (0, 0);
    while let Some((node, next)) = stack.last_mut() {
        work += 1;
        if work > COUNT_BUDGET {
            return cap;
        }
        let Some(next) = next.pop() else {
            on_way[index(*node)] = false;
            stack.pop();
            continue;
        };
        if next == destination {
            found += 1;
            if found >= cap {
                return cap;
            }
            let way: Vec<Node> = stack.iter().map(|(node, _)| *node).chain([destination]).collect();
            each(&way);
        } else if !on_way[index(next)] {
            on_way[index(next)] = true;
            stack.push((next, ways(next, &on_way)));
        }
    }
    found
}

/// Leaves at least one and at most `limit` routes from `source` to `destination`. There may be
/// fewer than `limit` where the maze has no room for them.
pub fn up_to_routes(maze: &mut Maze, random: &mut Random, source: Node, destination: Node, limit: usize) {
    one_route(maze, source, destination);
    if limit < 2 || source == destination {
        return;
    }
    let Some(way) = cheapest_way(maze, source, destination, &[]) else {
        return;
    };
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = maze.factory();
    let index = |node: Node| node.row * cols + node.col;
    // Where along the first route each cell hangs.
    let mut anchor = vec![None; rows * cols];
    for (step, &node) in way.iter().enumerate() {
        anchor[index(node)] = Some(step);
    }
    let mut queue = VecDeque::from(way.clone());
    while let Some(node) = queue.pop_front() {
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if anchor[index(next)].is_none() {
                anchor[index(next)] = anchor[index(node)];
                queue.push_back(next);
            }
        }
    }
    // Walls joining places that hang apart, with how far apart they are.
    let mut walls: Vec<(Node, usize)> = (0..rows * cols)
        .filter_map(|i| factory.at(i / cols, i % cols))
        .filter(|&node| maze[node] == BLOCK)
        .filter_map(|node| {
            let beside = || {
                node.neighbours_open_iter(maze, &maze.unit_shape)
                    .filter_map(|next| anchor[index(next)])
            };
            let apart = beside().max()? - beside().min()?;
            (apart > 0).then_some((node, apart))
        })
        .collect();
    random.shuffle(&mut walls);
    // Long ways round come first, since short cuts hardly count as other routes.
    walls.sort_by_key(|&(_, apart)| apart < way.len() / 8);
    let mut routes = 1;
    for (wall, _) in walls.into_iter().take(ROUTE_TRIES) {
        if routes >= limit {
            return;
        }
        maze[wall] = OPEN;
        let now = count_routes(maze, source, destination, limit + 1);
        if now > routes && now <= limit {
            routes = now;
        } else {
            maze[wall] = BLOCK;
        }
    }
    // Where no single wall gives a second route, a longer way round the middle may.
    if routes == 1 && way.len() >= 3 {
        let middle = &way[way.len() / 2..=way.len() / 2];
        let other = cheapest_way(maze, source, destination, middle).unwrap_or_default();
        let opened: Vec<Node> = other.into_iter().filter(|&node| maze[node] == BLOCK).collect();
        opened.iter().for_each(|&node| maze[node] = OPEN);
        if count_routes(maze, source, destination, limit + 1) > limit {
            opened.iter().for_each(|&node| maze[node] = BLOCK);
        }
    }
}

/// Keeps loops off the routes between a start and a goal: a loop whose area touches the routes at
/// one cell adds no route, since a route that went in there would have to leave by the same cell.
pub struct RouteGuard {
    cols: usize,
    /// For each open cell, the route cell its area hangs from; a route cell hangs from itself.
    /// None for walls and for cells in areas the routes do not reach.
    anchor: Vec<Option<usize>>,
}

impl RouteGuard {
    /// The guard for the routes from `source` to `destination`, or none when there are `cap`
    /// routes or more, or too many to walk.
    pub fn new(maze: &Maze, source: Node, destination: Node, cap: usize) -> Option<Self> {
        Self::over(maze, &[(source, destination)], cap)
    }

    /// The guard for the routes between each pair of `ends`, or none when any has `cap` routes or more, or too many
    /// to walk.
    pub(crate) fn over(maze: &Maze, ends: &[(Node, Node)], cap: usize) -> Option<Self> {
        let mut on_route = vec![false; maze.rows() * maze.cols()];
        for &(source, destination) in ends {
            let cells = route_cells(maze, source, destination, cap)?;
            on_route.iter_mut().zip(cells).for_each(|(on, also)| *on |= also);
        }
        let (rows, cols) = (maze.rows(), maze.cols());
        let factory = maze.factory();
        let mut anchor = vec![None; rows * cols];
        let mut queue = VecDeque::new();
        for (index, _) in on_route.iter().enumerate().filter(|(_, on)| **on) {
            anchor[index] = Some(index);
            queue.extend(factory.at(index / cols, index % cols));
        }
        while let Some(node) = queue.pop_front() {
            let from = anchor[node.row * cols + node.col];
            for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                let at = next.row * cols + next.col;
                if anchor[at].is_none() {
                    anchor[at] = from;
                    queue.push_back(next);
                }
            }
        }
        Some(Self { cols, anchor })
    }

    /// Whether opening `wall`, beside the open cells `beside`, keeps the routes as they are: they
    /// all hang from the same route cell, or none reaches the routes.
    fn allows(&self, beside: &[Node]) -> bool {
        let mut anchors = beside.iter().map(|node| self.anchor[node.row * self.cols + node.col]);
        let Some(first) = anchors.next() else { return true };
        anchors.all(|anchor| anchor == first)
    }

    /// Notes `wall` open, beside the open cells `beside`, which [`Self::allows`] allowed.
    fn open(&mut self, wall: Node, beside: &[Node]) {
        let first = beside.first().and_then(|node| self.anchor[node.row * self.cols + node.col]);
        self.anchor[wall.row * self.cols + wall.col] = first;
    }
}

/// Add up to `limit` independent cycles, preferring cells that add only one.
///
/// Existing connected components are never joined; `protected` cells are not modified; with a
/// `guard`, no loop adds a route between its ends. Returns the number of cycles added.
pub fn add_sparse_cycles(
    maze: &mut Maze,
    random: &mut Random,
    limit: usize,
    protected: &[Node],
    mut guard: Option<&mut RouteGuard>,
) -> usize {
    if limit == 0 {
        return 0;
    }
    let rows = maze.rows();
    let cols = maze.cols();
    let factory = maze.factory();
    let index = |node: Node| node.row * cols + node.col;
    let mut components = Components::new(rows * cols);
    let mut candidates = Vec::new();
    let mut eligible = vec![false; rows * cols];
    for row in 0..rows {
        for col in 0..cols {
            let node = factory.at(row, col).expect("coordinates are within the maze");
            if maze[node] == OPEN {
                for neighbor in node.neighbours_open_iter(maze, &maze.unit_shape) {
                    components.union(index(node), index(neighbor));
                }
            } else if maze[node] == BLOCK && !protected.contains(&node) {
                eligible[index(node)] = true;
                candidates.push(node);
            }
        }
    }
    random.shuffle(&mut candidates);
    let mut queued = eligible.clone();
    let mut pending = BinaryHeap::new();
    for (order, node) in candidates.into_iter().enumerate() {
        let count = node.neighbours_open_iter(maze, &maze.unit_shape).count();
        pending.push(Reverse((count.saturating_sub(1), order, node)));
    }
    let mut added = 0;
    let mut order = rows * cols;
    while let Some(Reverse((priority, _, node))) = pending.pop() {
        queued[index(node)] = false;
        let neighbors: Vec<_> = node.neighbours_open_iter(maze, &maze.unit_shape).collect();
        let increment = neighbors.len().saturating_sub(1);
        if increment != priority {
            pending.push(Reverse((increment, order, node)));
            order += 1;
            queued[index(node)] = true;
            continue;
        }
        if neighbors.len() < 2 || increment > limit - added {
            continue;
        }
        let root = components.root(index(neighbors[0]));
        if neighbors
            .iter()
            .skip(1)
            .any(|&neighbor| components.root(index(neighbor)) != root)
        {
            continue;
        }
        if let Some(guard) = guard.as_deref_mut() {
            if !guard.allows(&neighbors) {
                continue;
            }
            guard.open(node, &neighbors);
        }
        maze[node] = OPEN;
        eligible[index(node)] = false;
        components.union(index(node), index(neighbors[0]));
        added += increment;
        if added == limit {
            return added;
        }
        for neighbor in node.neighbours_block_iter(maze, &maze.unit_shape) {
            let next_index = index(neighbor);
            if eligible[next_index] && !queued[next_index] {
                let count = neighbor.neighbours_open_iter(maze, &maze.unit_shape).count();
                pending.push(Reverse((count.saturating_sub(1), order, neighbor)));
                order += 1;
                queued[next_index] = true;
            }
        }
    }
    added
}

/// Removes about `percent` of the dead ends by opening a blocked cell beside each, which adds
/// loops. Separate areas are never joined and `protected` cells are not opened. Some dead ends
/// have no cell that can be opened, so a high share may not be reached; with a `guard`, no cell
/// that would add a route between its ends is opened. Returns how many dead ends were asked for
/// and how many were removed.
pub fn braid(
    maze: &mut Maze,
    random: &mut Random,
    percent: u8,
    protected: &[Node],
    mut guard: Option<&mut RouteGuard>,
) -> (usize, usize) {
    if percent == 0 {
        return (0, 0);
    }
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = maze.factory();
    let index = |node: Node| node.row * cols + node.col;
    let nodes: Vec<Node> = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter_map(|(row, col)| factory.at(row, col))
        .collect();
    let mut components = Components::new(rows * cols);
    for &node in nodes.iter().filter(|&&node| maze[node] == OPEN) {
        for neighbor in node.neighbours_open_iter(maze, &maze.unit_shape) {
            components.union(index(node), index(neighbor));
        }
    }
    let is_dead_end =
        |maze: &Maze, node: Node| maze[node] == OPEN && node.neighbours_open_iter(maze, &maze.unit_shape).count() == 1;
    let mut dead_ends: Vec<Node> = nodes.iter().copied().filter(|&node| is_dead_end(maze, node)).collect();
    let total = dead_ends.len();
    let wanted = (total * usize::from(percent.min(100))).div_ceil(100);
    random.shuffle(&mut dead_ends);

    let mut removed = 0;
    for dead_end in dead_ends {
        if removed >= wanted {
            break;
        }
        if !is_dead_end(maze, dead_end) {
            continue;
        }
        let area = components.root(index(dead_end));
        // Cells that lead back into the same area, with how many dead ends each would remove
        // and how many loops it would add.
        let mut choices = vec![];
        for wall in dead_end.neighbours_block_iter(maze, &maze.unit_shape) {
            if protected.contains(&wall) {
                continue;
            }
            let open: Vec<Node> = wall.neighbours_open_iter(maze, &maze.unit_shape).collect();
            if open.len() < 2 || open.iter().any(|&node| components.root(index(node)) != area) {
                continue;
            }
            if guard.as_deref().is_some_and(|guard| !guard.allows(&open)) {
                continue;
            }
            let ends = open.iter().filter(|&&node| is_dead_end(maze, node)).count();
            choices.push((wall, ends, open.len() - 1));
        }
        let Some(&(_, ends, loops)) = choices.iter().max_by_key(|&&(_, ends, loops)| (ends, std::cmp::Reverse(loops)))
        else {
            continue;
        };
        choices.retain(|&(_, e, l)| (e, l) == (ends, loops));
        let (wall, ..) = choices[random.below(choices.len())];
        if let Some(guard) = guard.as_deref_mut() {
            let open: Vec<Node> = wall.neighbours_open_iter(maze, &maze.unit_shape).collect();
            guard.open(wall, &open);
        }
        maze[wall] = OPEN;
        components.union(index(wall), area);
        removed += ends;
    }
    (wanted, removed.min(wanted))
}

/// Shortens dead ends until about `percent` of the open cells are walls again, or none is left.
/// Only the tips are removed, so nothing is cut apart, and `protected` cells stay.
pub fn thin(maze: &mut Maze, random: &mut Random, percent: u8, protected: &[Node]) {
    if percent == 0 {
        return;
    }
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = maze.factory();
    let open: Vec<Node> = (0..rows * cols)
        .filter_map(|i| factory.at(i / cols, i % cols))
        .filter(|&node| maze[node] == OPEN)
        .collect();
    let mut wanted = open.len() * usize::from(percent.min(100)) / 100;
    let is_tip = |maze: &Maze, node: Node| {
        // A bridge or a stair stays: closing it would cut the tunnel under it or the floor beyond.
        maze[node] == OPEN
            && !protected.contains(&node)
            && maze.live(node).is_none()
            && maze.stair_from(node).is_none()
            && node.neighbours_open_iter(maze, &maze.unit_shape).count() == 1
    };
    let mut tips: Vec<Node> = open.into_iter().filter(|&node| is_tip(maze, node)).collect();
    // Round by round, so that every dead end shortens at about the same rate.
    while wanted > 0 && !tips.is_empty() {
        random.shuffle(&mut tips);
        let mut next = vec![];
        for tip in tips {
            if wanted == 0 || !is_tip(maze, tip) {
                continue;
            }
            let behind = tip.neighbours_open_iter(maze, &maze.unit_shape).next();
            maze[tip] = BLOCK;
            wanted -= 1;
            next.extend(behind.filter(|&node| is_tip(maze, node)));
        }
        tips = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::NodeFactory;

    #[test]
    fn start_and_goal_get_up_to_the_routes_asked_for() {
        for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle] {
            for seed in 0..3 {
                let factory = NodeFactory::new(15, 17);
                let (source, goal) = (factory.at(0, 0).unwrap(), factory.at(14, 16).unwrap());
                let mut tree = Maze::new(shape, 15, 17, BLOCK);
                crate::maze::generator::dfs(&mut tree, &mut Random::new(seed), &[source]).run();
                for limit in [1, 2, 5, 11] {
                    let mut maze = tree.clone();
                    up_to_routes(&mut maze, &mut Random::new(seed), source, goal, limit);
                    let routes = crate::maze::paths::all_simple_paths(&maze, source, goal, 20).paths.len();
                    assert!((limit.min(2)..=limit).contains(&routes), "{shape} seed {seed}: {routes} for {limit}");
                }
            }
        }
    }
    use crate::maze::{UnitShape, VOID};

    fn cycle_rank(maze: &Maze) -> usize {
        let mut components = Components::new(maze.rows() * maze.cols());
        let factory = NodeFactory::new(maze.rows(), maze.cols());
        let mut vertices = 0;
        let mut edges = 0;
        for row in 0..maze.rows() {
            for col in 0..maze.cols() {
                let node = factory.at(row, col).unwrap();
                if maze[node] != OPEN {
                    continue;
                }
                vertices += 1;
                for neighbor in node.neighbours_open_iter(maze, &maze.unit_shape) {
                    if node < neighbor {
                        edges += 1;
                        components.union(row * maze.cols() + col, neighbor.row * maze.cols() + neighbor.col);
                    }
                }
            }
        }
        let roots: std::collections::HashSet<_> = (0..maze.rows())
            .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
            .filter(|&(row, col)| maze.data[row][col] == OPEN)
            .map(|(row, col)| components.root(row * maze.cols() + col))
            .collect();
        edges + roots.len() - vertices
    }

    #[test]
    fn topology_neighbors_are_reciprocal() {
        for shape in UnitShape::ALL {
            let factory = NodeFactory::new(9, 9);
            for row in 0..9 {
                for col in 0..9 {
                    let node = factory.at(row, col).unwrap();
                    for neighbor in node.neighbours_iter(&shape) {
                        assert!(neighbor.neighbours_iter(&shape).any(|n| n == node), "{shape}: {node:?} {neighbor:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn cycles_respect_budget_and_existing_components() {
        for shape in UnitShape::ALL {
            let mut maze = Maze::new(shape, 15, 15, BLOCK);
            let source = NodeFactory::new(15, 15).at(7, 7).unwrap();
            crate::maze::generator::dfs(&mut maze, &mut Random::new(1), &[source]).run();
            let before = cycle_rank(&maze);
            let original = maze.data.clone();
            assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 0, &[source], None), 0);
            assert_eq!(maze.data, original);
            let added = add_sparse_cycles(&mut maze, &mut Random::new(1), 3, &[source], None);
            assert!(added <= 3);
            assert_eq!(cycle_rank(&maze), before + added, "{shape}");
            assert_eq!(maze[source], OPEN);
        }
    }

    #[test]
    fn protected_and_void_cells_are_untouched_and_impossible_budget_is_reported() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        let f = NodeFactory::new(3, 3);
        let center = f.at(1, 1).unwrap();
        maze[center] = BLOCK;
        maze[f.at(0, 0).unwrap()] = VOID;
        let data = maze.data.clone();
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 10, &[center], None), 0);
        assert_eq!(maze.data, data);
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 1, &[], None), 0);
        assert_eq!(maze.data, data);
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 3, &[], None), 3);
        assert_eq!(maze[center], OPEN);
    }

    #[test]
    fn a_single_bridge_creates_one_cycle() {
        let mut maze = Maze::from(
            UnitShape::Square,
            vec![vec![OPEN, BLOCK, OPEN], vec![OPEN, BLOCK, OPEN], vec![OPEN, OPEN, OPEN]],
        );
        let before = cycle_rank(&maze);
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 1, &[], None), 1);
        assert_eq!(cycle_rank(&maze), before + 1);
    }

    #[test]
    fn cycle_opens_a_second_valid_route() {
        let mut maze = Maze::from(
            UnitShape::Square,
            vec![vec![OPEN, BLOCK, OPEN], vec![OPEN, BLOCK, OPEN], vec![OPEN, OPEN, OPEN]],
        );
        let factory = NodeFactory::new(3, 3);
        let left = factory.at(0, 0).unwrap();
        let right = factory.at(0, 2).unwrap();
        let shortcut = factory.at(0, 1).unwrap();
        let other_blocked = factory.at(1, 1).unwrap();
        let original = crate::maze::solver::bfs(&maze, left, right).run();
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 1, &[other_blocked], None), 1);
        let alternate = crate::maze::solver::bfs(&maze, left, right).run();
        assert!(alternate.contains(&shortcut));
        assert!(!original.contains(&shortcut));
        assert!(alternate.len() < original.len());
        assert!(original.windows(2).chain(alternate.windows(2)).all(|pair| {
            pair[0]
                .neighbours_open_iter(&maze, &maze.unit_shape)
                .any(|node| node == pair[1])
        }));
    }

    #[test]
    fn a_cell_between_disconnected_components_is_not_opened() {
        let mut maze = Maze::from(UnitShape::Square, vec![vec![OPEN, BLOCK, OPEN]]);
        let before = maze.data.clone();
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 1, &[], None), 0);
        assert_eq!(maze.data, before);
    }

    #[test]
    fn multi_cycle_candidate_respects_remaining_budget() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        let center = NodeFactory::new(3, 3).at(1, 1).unwrap();
        maze[center] = BLOCK;
        let before = cycle_rank(&maze);
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 2, &[], None), 0);
        assert_eq!(maze[center], BLOCK);
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 3, &[], None), 3);
        assert_eq!(cycle_rank(&maze), before + 3);
    }

    #[test]
    fn cycle_rank_increases_exactly_on_every_shape() {
        for shape in UnitShape::ALL {
            let mut maze = Maze::new(shape, 9, 9, OPEN);
            let center = NodeFactory::new(9, 9).at(4, 4).unwrap();
            maze[center] = BLOCK;
            let increment = center.neighbours_open_iter(&maze, &shape).count() - 1;
            let before = cycle_rank(&maze);
            assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), increment, &[], None), increment, "{shape}");
            assert_eq!(cycle_rank(&maze), before + increment, "{shape}");
        }
    }

    #[test]
    fn loops_and_braiding_keep_off_the_routes_asked_for() {
        for shape in UnitShape::ALL {
            if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
                continue;
            }
            for seed in 0..2 {
                let factory = NodeFactory::new(21, 23);
                let (source, goal) = (factory.at(1, 1).unwrap(), factory.at(19, 21).unwrap());
                let mut maze = Maze::new(shape, 21, 23, BLOCK);
                crate::maze::generator::dfs(&mut maze, &mut Random::new(seed), &[source]).run();
                if maze[goal] != OPEN {
                    continue;
                }
                for limit in [1, 3] {
                    let mut copy = maze.clone();
                    let random = &mut Random::new(seed);
                    up_to_routes(&mut copy, random, source, goal, limit);
                    let routes = count_routes(&copy, source, goal, 50);
                    let (rank, ends, separate) = (cycle_rank(&copy), dead_ends(&copy), areas(&copy));
                    let mut guard = RouteGuard::new(&copy, source, goal, limit + 1).expect("few routes");
                    add_sparse_cycles(&mut copy, random, 30, &[source, goal], Some(&mut guard));
                    braid(&mut copy, random, 60, &[source, goal], Some(&mut guard));
                    let label = format!("{shape} seed {seed} limit {limit}");
                    assert_eq!(count_routes(&copy, source, goal, 50), routes, "{label}: the routes stay");
                    assert!(cycle_rank(&copy) > rank, "{label}: loops were added");
                    assert!(dead_ends(&copy) < ends, "{label}: dead ends were braided");
                    assert_eq!(areas(&copy), separate, "{label}: no areas joined");
                }
            }
        }
    }

    #[test]
    fn the_guard_refuses_a_wall_between_two_route_cells_and_allows_one_off_the_route() {
        // A straight corridor along the top row, and a pocket hanging from its middle.
        let factory = NodeFactory::new(5, 7);
        let mut maze = Maze::new(UnitShape::Square, 5, 7, BLOCK);
        let at = |row, col| factory.at(row, col).unwrap();
        for col in 0..7 {
            maze[at(0, col)] = OPEN;
        }
        for (row, col) in [(1, 3), (2, 3), (2, 4), (2, 5)] {
            maze[at(row, col)] = OPEN;
        }
        let guard = RouteGuard::new(&maze, at(0, 0), at(0, 6), 2).unwrap();
        // (1, 5) lies between the pocket and the route cell (0, 5): it would add a route.
        assert!(!guard.allows(&[at(0, 5), at(2, 5)]));
        // (1, 4) lies between the pocket and the route cell (0, 4) it does not hang from.
        assert!(!guard.allows(&[at(0, 4), at(1, 3), at(2, 4)]));
        // A wall touching only the pocket and the cell it hangs from closes a loop off the route.
        assert!(guard.allows(&[at(0, 3), at(2, 4)]));
    }

    fn dead_ends(maze: &Maze) -> usize {
        crate::engine::maze_stats(maze).dead_ends
    }

    fn areas(maze: &Maze) -> usize {
        let open = crate::engine::maze_stats(maze).open;
        let edges: usize = {
            let factory = NodeFactory::new(maze.rows(), maze.cols());
            (0..maze.rows() * maze.cols())
                .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
                .filter(|&node| maze[node] == OPEN)
                .map(|node| node.neighbours_open_iter(maze, &maze.unit_shape).count())
                .sum::<usize>()
                / 2
        };
        cycle_rank(maze) + open - edges
    }

    #[test]
    fn braiding_removes_dead_ends_without_joining_areas() {
        for shape in UnitShape::ALL {
            // A small Penrose grid is mostly void places; it is covered by its own tests.
            if matches!(shape, UnitShape::Penrose | UnitShape::AmmannBeenker) {
                continue;
            }
            let factory = NodeFactory::new(31, 31);
            let sources = [factory.at(3, 3).unwrap(), factory.at(27, 27).unwrap()];
            let mut maze = Maze::new(shape, 31, 31, BLOCK);
            crate::maze::generator::dfs(&mut maze, &mut Random::new(5), &sources).run();
            let (before, separate) = (dead_ends(&maze), areas(&maze));

            let mut unchanged = maze.clone();
            braid(&mut unchanged, &mut Random::new(1), 0, &[], None);
            assert_eq!(unchanged.data, maze.data);

            let braided = |percent| {
                let mut copy = maze.clone();
                braid(&mut copy, &mut Random::new(1), percent, &sources, None);
                assert_eq!(areas(&copy), separate, "{shape} {percent}%");
                for (old, new) in maze.data.iter().flatten().zip(copy.data.iter().flatten()) {
                    assert!(old == new || (*old, *new) == (BLOCK, OPEN));
                }
                copy
            };
            let (half, full) = (braided(50), braided(100));
            eprintln!("{shape}: dead ends {before} -> {} -> {}", dead_ends(&half), dead_ends(&full));
            assert!(dead_ends(&full) < dead_ends(&half), "{shape}");
            assert!(dead_ends(&half) < before, "{shape}");
            assert_eq!(braided(100).data, full.data);
        }
    }

    #[test]
    fn empty_mazes_have_no_candidates() {
        let mut maze = Maze::new(UnitShape::Square, 0, 0, BLOCK);
        assert_eq!(add_sparse_cycles(&mut maze, &mut Random::new(1), 4, &[], None), 0);
    }

    #[test]
    fn seeded_cycle_selection_is_repeatable() {
        let mut maze = Maze::new(UnitShape::Square, 15, 15, BLOCK);
        let source = NodeFactory::new(15, 15).at(7, 7).unwrap();
        crate::maze::generator::dfs(&mut maze, &mut Random::new(1), &[source]).run();
        let mut first = maze.clone();
        let mut second = maze;
        let a = add_sparse_cycles(&mut first, &mut Random::new(42), 3, &[source], None);
        let b = add_sparse_cycles(&mut second, &mut Random::new(42), 3, &[source], None);
        assert_eq!(a, b);
        assert_eq!(first.data, second.data);
    }
}
