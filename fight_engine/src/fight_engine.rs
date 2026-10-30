use shared::{Command, Creature, Difficulty, Team, board_tile_state::BoardTileState, difficulty};

use crate::{
    Outcome::{self, IllegalMove},
    board::Board,
    combat_entity::CombatEntity,
};

pub struct FightEngine {
    board_width: u32,
    board_height: u32,
    board: Option<Board>,

    combat_entities: Vec<CombatEntity>,
    currently_moving: usize,
}

impl FightEngine {
    pub fn init() -> FightEngine {
        Self {
            board_width: 12,
            board_height: 8,
            board: None,

            combat_entities: Vec::with_capacity(40),
            currently_moving: 0,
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
        self.create_creatures_queue();
        self.turn_end();
        // Reset moving to 0 to not buggy start from second position
        self.currently_moving = 0;
        Outcome::FightStarted
    }

    /// Everything works trhough commands - ui manages how fast opponent moves will occur
    pub fn process_command(&mut self, command: Command) -> Vec<Outcome> {
        match command {
            Command::EnterFight(team, difficulty) => vec![self.enter_fight(team, difficulty)],
            Command::Click(x, y) => self.player_click((x as u32, y as u32)),
            _ => vec![Outcome::UnknownCommand],
        }
    }

    fn player_click(&mut self, target_position: (u32, u32)) -> Vec<Outcome> {
        if !self.combat_entities[self.currently_moving].is_player {
            return vec![IllegalMove];
        }

        let Some(board) = &mut self.board else {
            return vec![IllegalMove];
        };

        let mut actions_really_taken: Vec<Outcome> = Vec::new();

        if board.is_move_possible(target_position) {
            self.combat_entities[self.currently_moving].move_to(target_position);
            actions_really_taken.push(Outcome::Moved(target_position.0, target_position.1));
        }

        actions_really_taken
    }

    fn create_opponent_team(&mut self, nmb_of_opponents: u32) -> Vec<Creature> {
        let mut opponent_team: Vec<Creature> = Vec::new();
        for _ in 0..nmb_of_opponents {
            opponent_team.push(Creature::default());
        }
        opponent_team
    }

    fn create_creatures_queue(&mut self) {
        self.combat_entities
            .sort_by_key(|a| a.creature.combat.initiative);
        self.currently_moving = 0;
    }

    fn turn_end(&mut self) {
        if let Some(brd) = &mut self.board {
            let curr_ent = &self.combat_entities[self.currently_moving];
            brd.create_move_board(curr_ent, &self.combat_entities);
            self.increse_queue_index();
        }
    }

    fn increse_queue_index(&mut self) {
        let count_alive = self.combat_entities.len();
        self.currently_moving += 1;
        if self.currently_moving == count_alive {
            self.create_creatures_queue();
        }
    }
}
