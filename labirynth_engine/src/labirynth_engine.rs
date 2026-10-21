use shared::{Command, Difficulty, SceneView};

use crate::{map::Map, outcome::Outcome};

/// This engine does not know if other engine should be called
pub struct LabirynthEngine {
    maps: Vec<Map>,
    current_map_id: usize,
}

impl LabirynthEngine {
    pub fn init(difficulty: Difficulty) -> Self {
        let mut map = Map::new(50, 50, difficulty);
        map.generate_map();
        let maps = vec![map];
        Self {
            maps,
            current_map_id: 0,
        }
    }

    pub fn make_action(&mut self, command: Command) -> Outcome {
        let curr_map = &mut self.maps[self.current_map_id];
        match command {
            Command::Move(dir) => curr_map.move_team(dir),
            Command::EnterLabirynth(id) => {
                self.current_map_id = id as usize;
                self.maps[self.current_map_id].enter_labirynth()
            }
            _ => Outcome::CommandUknown,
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
