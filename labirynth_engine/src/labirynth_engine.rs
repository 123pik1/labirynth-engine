use std::collections::HashSet;

use rand::RngExt;
use shared::{
    Difficulty,
    Direction::{self},
    Tile,
};

use crate::{map::Map, position::Position, tile_function::HasWalls};

pub struct LabirynthEngine {
    team_position: Position,
    maps: Vec<Map>,
    current_map_id: usize,
}

impl LabirynthEngine {
    pub fn init(difficulty: Difficulty) -> Self {
        let mut map = Map::new(50, 50);
        map.generate_map();
        let mut maps: Vec<Map> = Vec::new();
        maps.push(map);
        Self {
            team_position: Position::default(),
            maps: maps,
            current_map_id: 0,
        }
    }
}
