use std::collections::HashSet;

use rand::RngExt;
use shared::{
    Difficulty,
    Direction::{self},
    SceneView, Tile,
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

    pub fn get_scene_view(&self) -> SceneView<'_> {
        SceneView::Labirynth {
            tiles: &self.maps[self.current_map_id].tiles,
            width: self.maps[self.current_map_id].width,
            height: self.maps[self.current_map_id].height,
            player_pos: (self.team_position.x, self.team_position.y),
        }
    }
}
