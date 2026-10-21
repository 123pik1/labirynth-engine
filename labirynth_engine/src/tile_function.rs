use rand::RngExt;
use shared::{Direction, Tile};

pub(crate) trait HasWalls {
    fn choose_wall_to_break(&self) -> Option<Direction>;
}

impl HasWalls for Tile {
    fn choose_wall_to_break(&self) -> Option<Direction> {
        let mut rng = rand::rng();

        let mut available_walls = Vec::new();

        if !self.up {
            available_walls.push(Direction::Up);
        }
        if !self.down {
            available_walls.push(Direction::Down);
        }
        if !self.right {
            available_walls.push(Direction::Right);
        }
        if !self.left {
            available_walls.push(Direction::Left);
        }
        if available_walls.is_empty() {
            return None;
        }
        let random_index = rng.random_range(0..available_walls.len());
        Some(available_walls[random_index])
    }
}
