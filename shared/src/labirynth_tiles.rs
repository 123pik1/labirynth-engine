pub struct Corridor {}

pub struct Chamber {}

pub enum TileKind {
    Corridor(Corridor),
    Chamber(Chamber),
}

pub struct Tile {
    pub kind: TileKind,
    pub dicovered: bool,
}
