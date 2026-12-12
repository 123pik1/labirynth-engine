use fight_engine::FightEngine;
use labirynth_engine::LabirynthEngine;
use shared::{
    CombatantView, Command, Difficulty, FightPhase, FightSceneView, GameState, LabirynthPhase,
    Outcome, SceneView, Team, TownPhase,
};

use crate::{GameDataError, file_loader};

pub struct MainEngine {
    player_team: Team,
    current_state: GameState,
    labirynth_engine: LabirynthEngine,
    fight_engine: FightEngine,
    trap_difficulty: u8,
    fight_difficulty: Difficulty,
    trap_name: String,
    is_paused: bool,
    state_stack: Vec<GameState>,
}

impl Default for MainEngine {
    fn default() -> Self {
        Self {
            player_team: Team::default(),
            current_state: GameState::Town(TownPhase::default()),
            labirynth_engine: LabirynthEngine::init(Difficulty::default()),
            fight_engine: FightEngine::init(Vec::new()),
            trap_difficulty: 0,
            fight_difficulty: Difficulty::default(),
            trap_name: String::new(),
            is_paused: false,
            state_stack: Vec::new(),
        }
    }
}

impl MainEngine {
    pub fn init() -> Self {
        let data_dir = "./data";
        let game_data = file_loader::load_game_data(data_dir).unwrap();
        Self {
            player_team: game_data.player_team,
            current_state: GameState::default(),
            labirynth_engine: LabirynthEngine::init(game_data.labirynth_difficulty),
            fight_engine: FightEngine::init(game_data.opponent_templates),
            trap_difficulty: game_data.trap_difficulty,
            fight_difficulty: game_data.fight_difficulty,
            trap_name: String::new(),
            is_paused: false,
            state_stack: Vec::new(),
        }
    }

    pub fn process_command(&mut self, cmd: Command) -> Vec<Outcome> {
        let outcomes = match cmd {
            Command::Pause => {
                self.is_paused = !self.is_paused;
                Vec::new()
            }
            Command::EnterLabirynth(floor) => {
                let outcomes = self
                    .labirynth_engine
                    .make_action(Command::EnterLabirynth(floor));
                if outcomes.contains(&Outcome::EnteredLabirynth) {
                    self.current_state = GameState::Labirynth(LabirynthPhase::default());
                }
                outcomes
            }
            command @ Command::EnterFight(_, _) => self.enter_fight(command),
            command => match self.current_state {
                GameState::Labirynth(_) => self.labirynth_engine.make_action(command),
                GameState::Fight(_) => self.fight_engine.process_command(command),
                GameState::Town(_) | GameState::Trap(_) | GameState::Defeat => {
                    vec![Outcome::CommandUknown]
                }
            },
        };
        self.react_to_outcomes(&outcomes);
        outcomes
    }

    pub fn get_scene_view(&self) -> SceneView<'_> {
        match self.current_state {
            GameState::Labirynth(_) => self.labirynth_engine.get_scene_view(),
            GameState::Fight(_) => SceneView::Fight { view: self },
            GameState::Town(_) => SceneView::Town {},
            GameState::Trap(_) => SceneView::Trap {
                difficulty: self.trap_difficulty,
                trap_name: &self.trap_name,
            },
            GameState::Defeat => SceneView::Defeat,
        }
    }

    pub fn set_trap_scene(&mut self, difficulty: u8, trap_name: impl Into<String>) {
        self.trap_difficulty = difficulty;
        self.trap_name = trap_name.into();
        self.current_state = GameState::Trap(Default::default());
    }

    pub fn set_player_team(&mut self, team: Team) {
        self.player_team = team;
    }

    pub fn get_hud_view<'a>(&'a self, log_messages: &'a [String]) -> shared::HudView<'a> {
        shared::HudView {
            team_members: &self.player_team.members,
            gold: self.player_team.gold,
            log_messages,
        }
    }

    fn react_to_outcomes(&mut self, outcomes: &[Outcome]) {
        self.state_stack.push(self.current_state);
        let mut start_figt: bool = false;
        let mut start_trap: bool = false;
        for o in outcomes {
            match o {
                Outcome::Trap => {
                    // Same as for fight but for trap
                    //               start_trap = true;
                    //                   self.state_stack
                    //                     .push(GameState::Trap(shared::TrapPhase::ChooseTrap));
                }
                Outcome::Encounter => {
                    // Here call enter fight function
                    // It will show only wehn state will be Fight
                    start_figt = true;
                    self.state_stack
                        .push(GameState::Fight(FightPhase::ChooseEnemy));
                }
                Outcome::LeaderDied | Outcome::AllTeamDied => {
                    self.state_stack.push(GameState::Defeat);
                }
                Outcome::BattleWon | Outcome::TrapFinished | Outcome::ExitedLabirynth => {
                    self.state_stack.pop().unwrap_or_default();
                }
                _ => {}
            }
        }
        self.current_state = self.state_stack.pop().unwrap_or_default();
        if start_figt {
            let outcomes = self.enter_fight(Command::EnterFight(
                self.player_team.clone(),
                self.fight_difficulty,
            ));
            self.react_to_outcomes(&outcomes);
        }
    }

    fn enter_fight(&mut self, cmd: Command) -> Vec<Outcome> {
        let outcomes = self.fight_engine.process_command(cmd);
        if outcomes.contains(&Outcome::FightStarted) {
            self.current_state = GameState::Fight(FightPhase::Fighting);
        }
        outcomes
    }
}

impl FightSceneView for MainEngine {
    fn board_size(&self) -> (u32, u32) {
        self.fight_engine.board_size()
    }

    fn combatant_count(&self) -> usize {
        self.fight_engine.combatant_count()
    }

    fn combatant(&self, index: usize) -> Option<CombatantView<'_>> {
        self.fight_engine.combatant(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::Direction;

    #[test]
    fn entering_labirynth_exposes_and_updates_its_scene_view() {
        let mut engine = MainEngine::default();
        assert!(matches!(engine.get_scene_view(), SceneView::Town {}));

        let _ = engine.process_command(Command::EnterLabirynth(1));

        let direction = match engine.get_scene_view() {
            SceneView::Labirynth {
                tiles, player_pos, ..
            } => {
                assert_eq!(player_pos, (0, 0));
                let start_tile = &tiles[0];
                if start_tile.right {
                    Direction::Right
                } else {
                    assert!(start_tile.down);
                    Direction::Down
                }
            }
            _ => panic!("entering the labyrinth should expose its scene"),
        };

        let _ = engine.process_command(Command::Move(direction));

        match engine.get_scene_view() {
            SceneView::Labirynth { player_pos, .. } => match direction {
                Direction::Right => assert_eq!(player_pos, (1, 0)),
                Direction::Down => assert_eq!(player_pos, (0, 1)),
                _ => unreachable!(),
            },
            _ => panic!("movement should keep the labyrinth scene active"),
        }
    }

    #[test]
    fn invalid_floor_keeps_the_town_scene_active() {
        let mut engine = MainEngine::default();

        let _ = engine.process_command(Command::EnterLabirynth(2));

        assert!(matches!(engine.get_scene_view(), SceneView::Town {}));
    }
}
