pub struct Corridor {}

pub struct Chamber {}

pub enum TileKind {
    Corridor(Corridor),
    Chamber(Chamber),
    Undiscovered,
}

pub struct Tile {
    pub kind: TileKind,
    pub visited: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

impl Default for Tile {
    fn default() -> Self {
        Tile {
            kind: TileKind::Undiscovered,
            visited: false,
            up: true,
            down: true,
            left: true,
            right: true,
        }
    }
}
