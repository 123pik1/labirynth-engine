use shared::Tile;

pub struct LabirynthEngine {
    tiles: Vec<Tile>,
    width: u32,
    height: u32,
}

impl LabirynthEngine {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            tiles: Vec::with_capacity((width * height) as usize),
            width,
            height,
        }
    }

    /// Fills map iwth defaults Tiles
    fn init_map(&mut self) {
        for _ in 0..self.height * self.width {
            self.tiles.push(Tile::default());
        }
    }
}
