use shared::{
    Command, Difficulty,
    Outcome::{self, ExitedLabirynth},
    SceneView,
};

use crate::map::Map;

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

    pub fn make_action(&mut self, command: Command) -> Vec<Outcome> {
        match command {
            Command::Move(dir) => self.maps[self.current_map_id].move_team(dir),
            Command::EnterLabirynth(id) => {
                let Some(map_id) = id.checked_sub(1).map(usize::from) else {
                    return vec![Outcome::IllegalMove];
                };
                let Some(map) = self.maps.get_mut(map_id) else {
                    return vec![Outcome::IllegalMove];
                };
                self.current_map_id = map_id;
                vec![map.enter_labirynth()]
            }
            Command::ExitLabirynth => vec![self.exit_labirynth()],

            _ => vec![Outcome::CommandUknown],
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

    fn exit_labirynth(&mut self) -> Outcome {
        let curr_map = &self.maps[self.current_map_id];
        if curr_map.can_exit_labirynth() {
            ExitedLabirynth
        } else {
            Outcome::IllegalMove
        }
    }
}
