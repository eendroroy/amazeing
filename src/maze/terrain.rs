/// How costly an open cell is to cross.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Terrain {
    #[default]
    Plain,
    Mud,
    Water,
}

impl Terrain {
    /// Every kind, in the order they are declared.
    pub const ALL: [Terrain; 3] = [Terrain::Plain, Terrain::Mud, Terrain::Water];

    pub fn cost(self) -> u32 {
        match self {
            Terrain::Plain => 1,
            Terrain::Mud => 5,
            Terrain::Water => 10,
        }
    }
}
