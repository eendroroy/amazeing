use crate::engine::{Mark, Marks};
use crate::maze::{Node, OPEN, VOID};

/// The cells a user has picked as starting points and target.
#[derive(Debug, Clone, Default)]
pub(crate) struct Selection {
    pub(crate) sources: Vec<Node>,
    pub(crate) destination: Option<Node>,
}

impl Selection {
    #[cfg(test)]
    pub(crate) fn new(source: Option<Node>, destination: Option<Node>) -> Self {
        Self {
            sources: source.into_iter().collect(),
            destination,
        }
    }

    pub(crate) fn source(&self) -> Option<Node> {
        self.sources.first().copied()
    }

    /// Both ends, once a source and a destination are chosen.
    pub(crate) fn endpoints(&self) -> Option<(Node, Node)> {
        self.source().zip(self.destination)
    }

    pub(crate) fn is_pinned(&self, node: Node) -> bool {
        self.sources.contains(&node) || self.destination == Some(node)
    }

    /// Marks for everything currently selected.
    pub(crate) fn marks(&self) -> Marks {
        let sources = self.sources.iter().map(|&node| (node, Mark::Source));
        sources.chain(self.destination.map(|node| (node, Mark::Destination))).collect()
    }

    /// Picking for generation: any cell inside the maze, with several sources allowed.
    pub(crate) fn pick_for_generation(&mut self, node: Node, value: i8, as_destination: bool) -> Marks {
        if value == VOID {
            return vec![];
        }
        if as_destination {
            let previous = self.destination.replace(node).map(|old| (old, Mark::Block));
            previous.into_iter().chain([(node, Mark::Destination)]).collect()
        } else if let Some(index) = self.sources.iter().position(|source| *source == node) {
            self.sources.swap_remove(index);
            vec![(node, Mark::Block)]
        } else {
            self.sources.push(node);
            vec![(node, Mark::Source)]
        }
    }

    /// Picking for solving: one open source and one open destination.
    pub(crate) fn pick_for_solving(&mut self, node: Node, value: i8, as_destination: bool) -> Marks {
        if value != OPEN {
            return vec![];
        }
        let (previous, mark) = if as_destination {
            (self.destination.replace(node), Mark::Destination)
        } else {
            let previous = self.source();
            self.sources = vec![node];
            (previous, Mark::Source)
        };
        previous
            .map(|old| (old, Mark::Open))
            .into_iter()
            .chain([(node, mark)])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, NodeFactory};

    #[test]
    fn generation_picks_toggle_sources_and_move_the_destination() {
        let factory = NodeFactory::new(2, 2);
        let (a, b) = (factory.at(0, 0).unwrap(), factory.at(1, 1).unwrap());
        let mut selection = Selection::default();

        assert!(selection.pick_for_generation(a, VOID, false).is_empty());
        assert_eq!(selection.pick_for_generation(a, BLOCK, false), [(a, Mark::Source)]);
        assert_eq!(selection.pick_for_generation(b, BLOCK, false), [(b, Mark::Source)]);
        assert_eq!(selection.pick_for_generation(a, BLOCK, false), [(a, Mark::Block)]);
        assert_eq!(selection.sources, [b]);
        assert_eq!(selection.pick_for_generation(a, BLOCK, true), [(a, Mark::Destination)]);
        assert_eq!(selection.pick_for_generation(b, BLOCK, true), [(a, Mark::Block), (b, Mark::Destination)]);
    }

    #[test]
    fn solving_picks_keep_one_open_cell_at_each_end() {
        let factory = NodeFactory::new(2, 2);
        let (a, b) = (factory.at(0, 0).unwrap(), factory.at(1, 1).unwrap());
        let mut selection = Selection::default();

        assert!(selection.pick_for_solving(a, BLOCK, false).is_empty());
        assert_eq!(selection.pick_for_solving(a, OPEN, false), [(a, Mark::Source)]);
        assert_eq!(selection.endpoints(), None);
        assert_eq!(selection.pick_for_solving(b, OPEN, false), [(a, Mark::Open), (b, Mark::Source)]);
        assert_eq!(selection.pick_for_solving(a, OPEN, true), [(a, Mark::Destination)]);
        assert_eq!(selection.endpoints(), Some((b, a)));
    }
}
