use rand::RngExt;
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

    fn cut_map(&mut self) {
        let probability_border: u8 = 50;
        let mut rng = rand::rng();

        let base_position: u32 = 0;

        for x in 0..self.width {
            self.tiles[(base_position + x) as usize].up = false;
            self.tiles[(base_position + (self.height - 1) * self.width + x) as usize].down = false;
        }

        for y in 0..self.height {
            self.tiles[(base_position + y * self.width + self.width - 1) as usize].right = false;
            self.tiles[(base_position + y * self.width) as usize].left = false;
        }

        // Randomly delete ways
        for y in 0..self.height {
            for x in 0..self.width {
                // This tile, right and down neighbour
                let main_index = self.calculate_index(x, y);
                let right_index = self.calculate_index(x + 1, y);
                let down_index = self.calculate_index(x, y + 1);

                // Random chance of changing it
                let right_change: u8 = rng.random_range(0..=100);
                let down_change: u8 = rng.random_range(0..=100);

                if right_change <= probability_border && x < self.width - 1 {
                    self.tiles[main_index].right = false;
                    self.tiles[right_index].left = false;
                }

                if down_change <= probability_border && y < self.height - 1 {
                    self.tiles[main_index].down = false;
                    self.tiles[down_index].up = false;
                }
            }
        }
    }

    fn calculate_index(&self, x: u32, y: u32) -> usize {
        (x + y * self.width) as usize
    }
}
