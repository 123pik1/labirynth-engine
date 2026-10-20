use shared::{Command, GameState, LabirynthPhase, SceneView, Team};

pub struct MainEngine {
    player_team: Team,
    current_state: GameState,
    is_paused: bool,
}

impl Default for MainEngine {
    fn default() -> Self {
        Self {
            player_team: Team::default(),
            current_state: GameState::Labirynth(LabirynthPhase::default()),
            is_paused: false,
        }
    }
}

impl MainEngine {
    pub fn process_commant(&mut self, cmd: Command) {
        #[allow(clippy::single_match)]
        match cmd {
            Command::Pause => self.is_paused = !self.is_paused,
            _ => {}
        }
    }

    pub fn get_scene_view(&self) -> SceneView {
        SceneView::Town {}
    }
}
