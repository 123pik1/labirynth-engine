use shared::{Command, Creature, Team, board_tile_state::BoardTileState};

use crate::{Outcome, board::Board};

pub struct FightEngine {
    board_width: u32,
    board_height: u32,
    board: Option<Board>,
}

impl FightEngine {
    pub fn init() -> FightEngine {
        Self {
            board_width: 12,
            board_height: 8,
            board: None,
        }
    }

    /// 1. Create board
    /// Maybe in future randomize size of board
    /// 2. Create opponents team
    /// 3. Place player team
    /// 4. Place opponent team
    /// For now they will be placed in two columns - it will be changed in future
    fn enter_fight(&mut self) -> Outcome {
        let opponents = self.create_opponent_team(4);
        Outcome::FightStarted
    }

    pub fn process_command(&mut self, command: Command) -> Outcome {
        match command {
            Command::EnterFight => self.enter_fight(),
            _ => Outcome::UnknownCommand,
        }
    }

    fn create_opponent_team(&mut self, nmb_of_opponents: u32) -> Vec<Creature> {
        let mut opponent_team: Vec<Creature> = Vec::new();
        for _ in 0..nmb_of_opponents {
            opponent_team.push(Creature::default());
        }
        opponent_team
    }
}
