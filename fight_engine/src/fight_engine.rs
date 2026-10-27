use shared::{Command, Creature, Difficulty, Team, board_tile_state::BoardTileState, difficulty};

use crate::{Outcome, board::Board, combat_entity::CombatEntity};

pub struct FightEngine {
    board_width: u32,
    board_height: u32,
    board: Option<Board>,

    combat_entities: Vec<CombatEntity>,
}

impl FightEngine {
    pub fn init() -> FightEngine {
        Self {
            board_width: 12,
            board_height: 8,
            board: None,

            combat_entities: Vec::new(),
        }
    }

    /// 1. Create board
    /// Maybe in future randomize size of board
    /// 2. Create opponents team
    /// 3. Place player team
    /// 4. Place opponent team
    /// For now they will be placed in two columns - it will be changed in future
    fn enter_fight(&mut self, current_team: Team, difficulty: Difficulty) -> Outcome {
        let opponents = self.create_opponent_team(4);
        // Creates board
        let mut board = Board::init(self.board_width, self.board_height);
        self.combat_entities = board.place_creatures(current_team.members, opponents);
        self.actualise_creatures_queue();
        Outcome::FightStarted
    }

    /// Everything works trhough commands - ui manages how fast opponent moves will occur
    pub fn process_command(&mut self, command: Command) -> Outcome {
        match command {
            Command::EnterFight(team, difficulty) => self.enter_fight(team, difficulty),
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

    fn actualise_creatures_queue(&mut self) {
        self.combat_entities
            .sort_by_key(|a| a.creature.combat.initiative);
    }
}
