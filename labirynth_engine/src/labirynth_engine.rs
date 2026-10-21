use std::collections::HashSet;

use rand::RngExt;
use shared::{
    Command, Difficulty,
    Direction::{self},
    SceneView, Tile,
};

use crate::{map::Map, outcome::Outcome, position::Position, tile_function::HasWalls};

/// This engine does not know if other engine should be called
pub struct LabirynthEngine {
    maps: Vec<Map>,
    current_map_id: usize,
    difficulty: Difficulty,
}

impl LabirynthEngine {
    pub fn init(difficulty: Difficulty) -> Self {
        let mut map = Map::new(50, 50);
        map.generate_map();
        let mut maps = vec![map];
        Self {
            maps,
            current_map_id: 0,
            difficulty,
        }
    }

    pub fn make_action(&mut self, command: Command) -> Outcome {
        let curr_map = &mut self.maps[self.current_map_id];
        match command {
            Command::Move(dir) => {if curr_map.is_move_possible(dir) {
                    return Outcome::IllegalMove;
                }

                return Outcome::Moved;
            },
            _ => Outcome::CommandUknown
            }
        }
    }

    pub fn get_scene_view(&self) -> SceneView<'_> {
        let curr_map = &self.maps[self.current_map_id];
        SceneView::Labirynth {
            tiles: &curr_map.tiles,
            width: curr_map.width,
            height: curr_map.height,
            player_pos: (curr_map.team_position.x, curr_map.team_position.y),
        }
    }
}
