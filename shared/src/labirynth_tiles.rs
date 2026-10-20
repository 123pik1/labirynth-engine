pub struct Corridor {}

pub struct Chamber {}

pub enum TileKind {
    Corridor(Corridor),
    Chamber(Chamber),
    Undiscovered,
}

pub struct Tile {
    pub kind: TileKind,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl Default for Tile {
    fn default() -> Self {
        Tile {
            kind: shared::TileKind::Undiscovered,
            up: true,
            down: true,
            left: true,
            right: true,
        }
    }
}
