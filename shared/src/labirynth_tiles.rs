pub struct Corridor {}

pub struct Chamber {}

pub enum TileKind {
    Corridor(Corridor),
    Chamber(Chamber),
    Undiscovered,
}

pub struct Tile {
    pub kind: TileKind,
    pub dicovered: bool,
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}
