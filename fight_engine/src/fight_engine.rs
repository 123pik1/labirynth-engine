use shared::{
    CombatantView, Command, Creature, Difficulty,
    Outcome::{self, AttackedWithRanged, IllegalMove},
    Team,
};

use crate::{
    board::{self, Board},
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

    /// 1. Create board - Maybe in future randomize size of board
    /// 2. Create opponents team
    /// 3. Place player team
    /// 4. Place opponent team
    ///
    /// For now they will be placed in two columns - it will be changed in future
    fn enter_fight(&mut self, current_team: Team, difficulty: Difficulty) -> Outcome {
        let opponents = self.create_opponent_team(4);
        // Creates board
        let mut board = Board::init(self.board_width, self.board_height);
        self.combat_entities = board.place_creatures(current_team.members, opponents);
        self.board = Some(board);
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
            // For now melee attack is left click
            Command::Click(x, y) => self.player_click((x as u32, y as u32)),
            // For now ranged attack is right button
            Command::RightClick(x, y) => self.player_ranged_attack((x as u32, y as u32)),
            Command::EnemyMove => self.enemy_move(),
            _ => vec![Outcome::CommandUknown],
        }
    }

    pub fn board_size(&self) -> (u32, u32) {
        (self.board_width, self.board_height)
    }

    pub fn combatant_count(&self) -> usize {
        self.combat_entities.len()
    }

    pub fn combatant(&self, index: usize) -> Option<CombatantView<'_>> {
        self.combat_entities.get(index).map(|entity| CombatantView {
            creature: &entity.creature,
            position: entity.position,
            is_player: entity.is_player,
        })
    }

    fn enemy_move(&mut self) -> Vec<Outcome> {
        if self.combat_entities[self.currently_moving].is_player {
            return vec![Outcome::IllegalMove];
        }
        let Some(board) = &mut self.board else {
            return vec![Outcome::IllegalMove];
        };

        let enemy = &mut self.combat_entities[self.currently_moving];

        let mut actions_really_taken: Vec<Outcome> = Vec::new();

        for entity in &self.combat_entities {
            let possible_attack = board.is_melee_attack_possible(entity.position);
        }

        actions_really_taken
    }

    fn player_click(&mut self, target_position: (u32, u32)) -> Vec<Outcome> {
        if !self.combat_entities[self.currently_moving].is_player {
            return vec![Outcome::IllegalMove];
        }

        let Some(board) = &mut self.board else {
            return vec![Outcome::IllegalMove];
        };

        let mut actions_really_taken: Vec<Outcome> = Vec::new();

        if board.is_move_possible(target_position) {
            self.combat_entities[self.currently_moving].move_to(target_position);
            actions_really_taken.push(Outcome::Moved(target_position.0, target_position.1));
        } else if let Some(id) = board.is_melee_attack_possible(target_position) {
            if let Some(move_to_adjanced) =
                Self::generate_possible_move_to_adjanced(&board, target_position)
            {
                self.combat_entities[self.currently_moving].move_to(move_to_adjanced);
                actions_really_taken.push(Outcome::Moved(move_to_adjanced.0, move_to_adjanced.1));
            } else {
                return vec![Outcome::IllegalMove];
            };

            // attack code
            let mut attacker = self.combat_entities[self.currently_moving].clone();
            let mut is_still_alive = true;
            if let Some(attacked) = self
                .combat_entities
                .iter_mut()
                .find(|x| x.creature.id == id)
            {
                attacker.attack(attacked);
                is_still_alive = attacked.is_alive();
            }
            self.combat_entities[self.currently_moving] = attacker;
            actions_really_taken.push(Outcome::AttackedWithMelee(id as usize));
            if !is_still_alive {
                actions_really_taken.push(Outcome::OpponentKilled(id as usize));
            }
        }

        actions_really_taken
    }

    fn generate_possible_move_to_adjanced(
        board: &Board,
        target_position: (u32, u32),
    ) -> Option<(u32, u32)> {
        // Indexes of tiles if move is possible
        // 0 1 2
        // 3 # 4
        // 5 6 7
        let mut possible_moves_to_adjanced: Vec<(u32, u32)> = Vec::new();
        for x in -1..2 {
            for y in -1..2 {
                if x == 0 && y == 0 {
                    continue;
                }
                let pos = (
                    (target_position.0 as i64)
                        .checked_add(x)
                        .unwrap_or(target_position.0 as i64) as u32,
                    (target_position.1 as i64)
                        .checked_add(y)
                        .unwrap_or(target_position.1 as i64) as u32,
                );
                if board.is_move_possible(pos) {
                    possible_moves_to_adjanced.push(pos);
                }
            }
        }
        if possible_moves_to_adjanced.is_empty() {
            return None;
        }

        Some(possible_moves_to_adjanced[0])
    }

    fn player_ranged_attack(&mut self, target_position: (u32, u32)) -> Vec<Outcome> {
        if Board::is_adjancent(
            self.combat_entities[self.currently_moving].position,
            target_position,
        ) {
            return vec![Outcome::IllegalMove];
        }

        let Some(board) = &self.board else {
            return vec![Outcome::IllegalMove];
        };
        let Some(id) = board.is_ranged_attak_possible(target_position) else {
            return vec![Outcome::IllegalMove];
        };

        vec![AttackedWithRanged(id as usize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combatants_are_exposed_as_borrowed_view_data() {
        let mut engine = FightEngine::init();
        engine.combat_entities = vec![CombatEntity::init(Creature::default(), 3, 4, true)];

        assert_eq!(engine.board_size(), (12, 8));
        assert_eq!(engine.combatant_count(), 1);
        let combatant = engine.combatant(0).expect("combatant should be visible");
        assert_eq!(combatant.position, (3, 4));
        assert!(combatant.is_player);
        assert!(engine.combatant(1).is_none());
    }
}
