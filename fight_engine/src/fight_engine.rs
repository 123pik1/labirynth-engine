use shared::{Command, Creature, board_tile_state::BoardTileState};

use crate::Outcome;

pub struct FightEngine {
    /// 0 - walkable, -[x] -> hard terrain with x cost, 1 - unwalkable
    /// It is only terrain - does not contain information about players position
    board_tiles: Vec<i32>,
    /// Buffer for current move - contains position of creatures
    current_move_board: Vec<BoardTileState>,
    board_width: u32,
    board_height: u32,
    opponent_team: Vec<Creature>,
}

impl FightEngine {
    pub fn init() -> FightEngine {
        Self {
            board_tiles: Vec::new(),
            current_move_board: Vec::new(),
            board_width: 12,
            board_height: 8,
            opponent_team: Vec::new(),
        }
    }

    /// 1. Create board
    /// Maybe in future randomize size of board
    /// 2. Create opponents team
    /// 3. Place player team
    fn enter_fight(&mut self) -> Outcome {
        self.create_board(self.board_width, self.board_height);
        self.create_opponent_team(4);
        Outcome::FightStarted
    }

    pub fn process_command(&mut self, command: Command) -> Outcome {
        match command {
            Command::EnterFight => self.enter_fight(),
            _ => Outcome::UnknownCommand,
        }
    }

    /// Create board with size
    /// Currently simple "placeholder"
    fn create_board(&mut self, width: u32, height: u32) {
        self.board_tiles = Vec::new();
        for _ in 0..width * height {
            self.board_tiles.push(0);
        }
    }

    fn create_opponent_team(&mut self, nmb_of_opponents: u32) {
        for _ in 0..nmb_of_opponents {
            self.opponent_team.push(Creature::default());
        }
    }
}
