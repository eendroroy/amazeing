//! Mazes for a micromouse contest, and the rules a contest maze keeps.

use super::mouse::{Rooms, SIDES};
use crate::maze::{Maze, Random};

/// The sizes a contest maze is made in, in rooms a side: a full-size contest's and a half-size one's.
pub(crate) const CONTEST_SIZES: [usize; 2] = [16, 32];
/// One dead end in this many keeps its three walls.
const KEPT_DEAD_ENDS: usize = 2;

/// A corner between rooms, by the room below and right of it, as (row, column).
type Corner = (usize, usize);
/// A wall, as a room and its side.
type Wall = (usize, usize);

/// What a contest asks of its maze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rule {
    /// Every room can be reached.
    AllReached,
    /// The start has exactly three walls.
    StartWalled,
    /// The goal has one way in.
    OneWayIn,
    /// The goal is two rooms by two, with nothing standing between them.
    HollowGoal,
    /// Every corner but the one in the goal has a wall.
    WallAtCorners,
    /// Keeping a hand on a wall does not lead to the goal.
    NotByWall,
}

/// Each rule of a contest maze, and whether these rooms keep it.
pub(crate) fn contest_rules(rooms: &Rooms) -> [(Rule, bool); 6] {
    let open = |room: usize, side: usize| !rooms.wall(room, side);
    let far = rooms.distances(&[rooms.start], open);
    let is_goal = |room: usize| rooms.goals.contains(&room);
    let ways_in = (rooms.goals.iter())
        .flat_map(|&goal| (0..SIDES).map(move |side| (goal, side)))
        .filter(|&(goal, side)| open(goal, side) && rooms.next(goal, side).is_some_and(|next| !is_goal(next)))
        .count();
    let middle = goal_corner(rooms);
    let corners = (1..rooms.height)
        .flat_map(|row| (1..rooms.width).map(move |col| (row, col)))
        .all(|corner| Some(corner) == middle || walls_at(rooms, corner) > 0);
    [
        (Rule::AllReached, far.iter().all(|&far| far != u32::MAX)),
        (Rule::StartWalled, (0..SIDES).filter(|&side| rooms.wall(rooms.start, side)).count() == 3),
        (Rule::OneWayIn, ways_in == 1),
        (Rule::HollowGoal, middle.is_some_and(|corner| walls_at(rooms, corner) == 0)),
        (Rule::WallAtCorners, corners),
        (Rule::NotByWall, !follows_to_goal(rooms, SIDES - 1) && !follows_to_goal(rooms, 1)),
    ]
}

/// The corner in the middle of a goal two rooms by two.
fn goal_corner(rooms: &Rooms) -> Option<Corner> {
    let mut goals = rooms.goals.clone();
    goals.sort_unstable();
    let &[first, ..] = goals.as_slice() else { return None };
    let square = [first, first + 1, first + rooms.width, first + rooms.width + 1];
    let (row, col) = (first / rooms.width, first % rooms.width);
    (goals == square && col + 1 < rooms.width).then_some((row + 1, col + 1))
}

/// The four places a wall may meet an inner corner.
fn around(rooms: &Rooms, (row, col): Corner) -> [Wall; SIDES] {
    let room = |row: usize, col: usize| row * rooms.width + col;
    [
        (room(row - 1, col - 1), 1),
        (room(row - 1, col), 2),
        (room(row, col - 1), 1),
        (room(row - 1, col - 1), 2),
    ]
}

fn walls_at(rooms: &Rooms, corner: Corner) -> usize {
    around(rooms, corner)
        .into_iter()
        .filter(|&(room, side)| rooms.wall(room, side))
        .count()
}

/// Whether walking with a hand on the wall `hand` quarter turns clockwise of ahead comes to a goal.
fn follows_to_goal(rooms: &Rooms, hand: usize) -> bool {
    let (mut room, mut heading) = (rooms.start, rooms.heading());
    let mut been = vec![[false; SIDES]; rooms.len()];
    while !std::mem::replace(&mut been[room][heading], true) {
        if rooms.goals.contains(&room) {
            return true;
        }
        let ways = [hand, 0, SIDES - hand, 2].map(|turn| (heading + turn) % SIDES);
        let Some(side) = ways.into_iter().find(|&side| !rooms.wall(room, side)) else {
            return false;
        };
        (room, heading) = (rooms.next(room, side).unwrap_or(room), side);
    }
    false
}

/// A contest maze of `size` rooms a side, the same each time for a seed. `size` is even and at least 8.
pub(crate) fn contest_maze(size: usize, seed: u32) -> Option<Maze> {
    let mut rooms = Rooms::closed(size, size)?;
    let random = &mut Random::new(seed);
    carve(&mut rooms, random);
    open_dead_ends(&mut rooms, random);
    part_goal_from_rim(&mut rooms, random);
    Some(rooms.maze())
}

/// Whether the wall may be moved: not an outer one, nor one of the start or round the goal.
fn is_free(rooms: &Rooms, room: usize, side: usize) -> bool {
    let kept = |room: usize| room == rooms.start || rooms.goals.contains(&room);
    !kept(room) && rooms.next(room, side).is_some_and(|next| !kept(next))
}

/// One way between any two rooms: a winding tree through all but the start and the goal, which hang on it by one
/// opening each.
fn carve(rooms: &mut Rooms, random: &mut Random) {
    let (start, goals) = (rooms.start, rooms.goals.clone());
    for &goal in &goals {
        for side in 0..SIDES {
            if rooms.next(goal, side).is_some_and(|next| goals.contains(&next)) {
                rooms.set_wall(goal, side, false);
            }
        }
    }
    let rim: Vec<(usize, usize)> = (goals.iter())
        .flat_map(|&goal| (0..SIDES).map(move |side| (goal, side)))
        .filter(|&(goal, side)| rooms.wall(goal, side))
        .collect();
    let (goal, side) = rim[random.below(rim.len())];
    rooms.set_wall(goal, side, false);
    // Up from the start.
    rooms.set_wall(start, 0, false);

    let mut been = vec![false; rooms.len()];
    let first = rooms.next(start, 0).unwrap_or(start);
    been[first] = true;
    let mut stack = vec![first];
    while let Some(&room) = stack.last() {
        let ways: Vec<usize> = (0..SIDES)
            .filter(|&side| is_free(rooms, room, side) && rooms.next(room, side).is_some_and(|next| !been[next]))
            .collect();
        if ways.is_empty() {
            stack.pop();
            continue;
        }
        let side = ways[random.below(ways.len())];
        rooms.set_wall(room, side, false);
        let next = rooms.next(room, side).unwrap_or(room);
        been[next] = true;
        stack.push(next);
    }
}

/// Opens a wall of some dead ends, so there are ways round, leaving a wall at every corner.
fn open_dead_ends(rooms: &mut Rooms, random: &mut Random) {
    let mut order: Vec<usize> = (0..rooms.len()).collect();
    random.shuffle(&mut order);
    for room in order {
        let walls: Vec<usize> = (0..SIDES).filter(|&side| rooms.wall(room, side)).collect();
        if walls.len() < 3 || random.below(KEPT_DEAD_ENDS) > 0 {
            continue;
        }
        let ways: Vec<usize> = walls
            .into_iter()
            .filter(|&side| is_free(rooms, room, side) && leaves_corners(rooms, room, side))
            .collect();
        if !ways.is_empty() {
            rooms.set_wall(room, ways[random.below(ways.len())], false);
        }
    }
}

/// The two corners a wall runs between.
fn wall_ends(rooms: &Rooms, room: usize, side: usize) -> [Corner; 2] {
    let (row, col) = (room / rooms.width, room % rooms.width);
    match side {
        0 => [(row, col), (row, col + 1)],
        1 => [(row, col + 1), (row + 1, col + 1)],
        2 => [(row + 1, col), (row + 1, col + 1)],
        _ => [(row, col), (row + 1, col)],
    }
}

/// Whether the corner is on the outer wall.
fn is_outer(rooms: &Rooms, (row, col): Corner) -> bool {
    row == 0 || col == 0 || row == rooms.height || col == rooms.width
}

/// Whether both ends of a wall keep another wall without it.
fn leaves_corners(rooms: &Rooms, room: usize, side: usize) -> bool {
    wall_ends(rooms, room, side)
        .into_iter()
        .all(|corner| is_outer(rooms, corner) || walls_at(rooms, corner) > 1)
}

/// Opens walls until those round the goal hang on none that reach the outer wall. A hand kept on a wall from the
/// start then never comes to the goal. Each opening is on a line of walls, so its corners keep the line's others.
fn part_goal_from_rim(rooms: &mut Rooms, random: &mut Random) {
    while let Some(line) = goal_to_rim(rooms) {
        let free: Vec<Wall> = (line.into_iter()).filter(|&(room, side)| is_free(rooms, room, side)).collect();
        if free.is_empty() {
            return;
        }
        let (room, side) = free[random.below(free.len())];
        rooms.set_wall(room, side, false);
    }
}

/// The shortest line of walls from round the goal to the outer wall, if they hang together.
fn goal_to_rim(rooms: &Rooms) -> Option<Vec<Wall>> {
    let width = rooms.width + 1;
    let index = |(row, col): Corner| row * width + col;
    let mut from: Vec<Option<(Wall, Corner)>> = vec![None; width * (rooms.height + 1)];
    let mut been = vec![false; from.len()];
    let mut queue = std::collections::VecDeque::new();
    let round = (rooms.goals.iter()).flat_map(|&goal| (0..SIDES).flat_map(move |side| wall_ends(rooms, goal, side)));
    for corner in round.filter(|&corner| walls_at_any(rooms, corner)) {
        if !std::mem::replace(&mut been[index(corner)], true) {
            queue.push_back(corner);
        }
    }
    while let Some(corner) = queue.pop_front() {
        if is_outer(rooms, corner) {
            let (mut line, mut at) = (vec![], corner);
            while let Some((wall, earlier)) = from[index(at)] {
                line.push(wall);
                at = earlier;
            }
            return Some(line);
        }
        for (room, side) in around(rooms, corner) {
            if !rooms.wall(room, side) {
                continue;
            }
            let ends = wall_ends(rooms, room, side);
            let other = if ends[0] == corner { ends[1] } else { ends[0] };
            if !std::mem::replace(&mut been[index(other)], true) {
                from[index(other)] = Some(((room, side), corner));
                queue.push_back(other);
            }
        }
    }
    None
}

/// Whether a wall stands at the corner; the one inside the goal has none.
fn walls_at_any(rooms: &Rooms, corner: Corner) -> bool {
    is_outer(rooms, corner) || walls_at(rooms, corner) > 0
}

#[cfg(test)]
mod tests {
    use super::super::mouse::{Explorer, Mouse, Part};
    use super::*;
    use crate::file::parse_maze;

    fn kept(maze: &Maze) -> Vec<Rule> {
        let rooms = Rooms::of(maze).unwrap();
        let rules = contest_rules(&rooms);
        rules.into_iter().filter(|(_, kept)| *kept).map(|(rule, _)| rule).collect()
    }

    #[test]
    fn contest_mazes_keep_every_rule_whatever_the_seed() {
        for seed in 0..500 {
            let maze = contest_maze(16, seed).unwrap();
            assert_eq!((maze.rows(), maze.cols()), (33, 33));
            assert_eq!(kept(&maze).len(), 6, "seed {seed}: {:?}", kept(&maze));
        }
        for seed in 0..40 {
            assert_eq!(kept(&contest_maze(32, seed).unwrap()).len(), 6, "seed {seed}");
        }
        assert_eq!(kept(&contest_maze(8, 1).unwrap()).len(), 6);
    }

    #[test]
    fn a_seed_makes_the_same_contest_maze_and_the_mouse_runs_it() {
        for size in CONTEST_SIZES {
            let maze = contest_maze(size, 7).unwrap();
            assert_eq!(maze.data, contest_maze(size, 7).unwrap().data);
            assert_ne!(maze.data, contest_maze(size, 8).unwrap().data);
            // It opens from its own map as it was, ends and all.
            let back = parse_maze(&crate::micromouse::map_text(&maze).unwrap()).unwrap();
            assert_eq!((&back.data, &back.ends), (&maze.data, &maze.ends));
            let rooms = Rooms::of(&maze).unwrap();
            for explorer in Explorer::ALL {
                let mut mouse = Mouse::new(&rooms, explorer);
                while mouse.step(&rooms).is_some() {}
                let by_wall = matches!(explorer, Explorer::RightHand | Explorer::LeftHand);
                let end = if by_wall { Part::Circling } else { Part::Done };
                assert_eq!(mouse.part(), end, "{explorer:?} {size}");
            }
        }
    }

    #[test]
    fn each_broken_rule_is_told_apart() {
        let open = "\
+---+---+---+---+
|               |
+   +   +   +   +
|               |
+   +   +   +   +
|               |
+   +   +   +   +
|               |
+---+---+---+---+
";
        // Nothing stands near the goal, so a hand on the outer wall goes round it.
        assert_eq!(kept(&parse_maze(open).unwrap()), [Rule::AllReached, Rule::HollowGoal, Rule::NotByWall]);
        let spiral = "\
+---+---+---+---+
|               |
+   +---+---+   +
|   |       |   |
+   +   +   +   +
|   |       |   |
+   +---+   +   +
| S |           |
+---+---+---+---+
";
        // One way in, but it is where a hand on the wall leads.
        let rules = kept(&parse_maze(spiral).unwrap());
        assert!(rules.contains(&Rule::OneWayIn) && rules.contains(&Rule::StartWalled), "{rules:?}");
        assert!(!rules.contains(&Rule::NotByWall), "{rules:?}");
    }
}
