use std::{cmp::Reverse, vec};

use rand::RngExt;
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
    opponent_templates: Vec<Creature>,
    currently_moving: usize,
}

impl FightEngine {
    pub fn init(opponent_templates: Vec<Creature>) -> FightEngine {
        Self {
            board_width: 12,
            board_height: 8,
            board: None,

            combat_entities: Vec::with_capacity(40),
            opponent_templates,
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
        let Some(opponents) = self.create_opponent_team(4) else {
            return Outcome::IllegalMove;
        };
        // Creates board
        let mut board = Board::init(self.board_width, self.board_height);
        self.combat_entities = board.place_creatures(current_team.members, opponents);
        self.board = Some(board);
        self.create_creatures_queue();
        self.prepare_current_turn();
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
            is_active: index == self.currently_moving,
        })
    }

    fn enemy_move(&mut self) -> Vec<Outcome> {
        if self.combat_entities[self.currently_moving].is_player {
            return vec![Outcome::IllegalMove];
        }
        let Some(board) = &mut self.board else {
            return vec![Outcome::IllegalMove];
        };

        let mut move_target: Option<(u32, u32)> = None;
        let mut possible_attack: Option<u64> = None;

        let mut actions_really_taken: Vec<Outcome> = Vec::new();

        // Attack when possible
        // Prefer melee
        for entity in &self.combat_entities {
            possible_attack = board.is_attack_possible(entity.position);
            move_target = Self::generate_possible_move_to_adjanced(board, entity.position);
            if !possible_attack.is_none() {
                break;
            }
        }

        // distance attack can be only without move
        let mut is_ranged = true;

        if let Some(move_pos) = move_target {
            actions_really_taken.push(Outcome::OpponentMoved(move_pos.0, move_pos.1));
            self.combat_entities[self.currently_moving].move_to(move_pos);
            is_ranged = false;
        }

        let mut is_still_alive = true;

        if let Some(attack) = possible_attack {
            let mut attacker = self.combat_entities[self.currently_moving].clone();
            for i in self.combat_entities.iter_mut() {
                if attack == i.id {
                    attacker.attack(i, is_ranged);
                    if is_ranged {
                        actions_really_taken
                            .push(Outcome::OpponentAttackedWithRanged(attack as usize));
                    } else {
                        actions_really_taken
                            .push(Outcome::OpponentAttackedWithMelee(attack as usize));
                    }
                    is_still_alive = i.is_alive();
                    break;
                }
            }
            self.combat_entities[self.currently_moving] = attacker;
        }

        if !is_still_alive {
            actions_really_taken.push(Outcome::OpponentKilled(
                possible_attack.unwrap_or(0) as usize
            ));
        }

        let mut turn_outcoms = self.turn_end();
        actions_really_taken.append(&mut turn_outcoms);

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
                Self::generate_possible_move_to_adjanced(board, target_position)
            {
                self.combat_entities[self.currently_moving].move_to(move_to_adjanced);
                actions_really_taken.push(Outcome::Moved(move_to_adjanced.0, move_to_adjanced.1));
            } else {
                return vec![Outcome::IllegalMove];
            };

            // attack code
            let mut attacker = self.combat_entities[self.currently_moving].clone();
            let mut is_still_alive = true;
            if let Some(attacked) = self.combat_entities.iter_mut().find(|x| x.id == id) {
                attacker.attack(attacked, false);
                is_still_alive = attacked.is_alive();
            }
            self.combat_entities[self.currently_moving] = attacker;
            actions_really_taken.push(Outcome::AttackedWithMelee(id as usize));
            if !is_still_alive {
                actions_really_taken.push(Outcome::Killed(id as usize));
            }
        } else {
            return vec![Outcome::IllegalMove];
        }

        let mut turn_outcoms = self.turn_end();
        actions_really_taken.append(&mut turn_outcoms);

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

        let mut actions_really_taken: Vec<Outcome> = Vec::new();

        let mut attacker = self.combat_entities[self.currently_moving].clone();

        for ent in self.combat_entities.iter_mut() {
            if id == ent.id {
                attacker.attack(ent, true);
                actions_really_taken.push(AttackedWithRanged(id as usize));
                if !ent.is_alive() {
                    actions_really_taken.push(Outcome::Killed(id as usize));
                }
            }
        }

        self.combat_entities[self.currently_moving] = attacker;

        let mut turn_outcoms = self.turn_end();
        actions_really_taken.append(&mut turn_outcoms);

        actions_really_taken
    }

    fn create_opponent_team(&self, nmb_of_opponents: u32) -> Option<Vec<Creature>> {
        if self.opponent_templates.is_empty() {
            return None;
        }

        // Randomly choose opponent team
        let mut rng = rand::rng();
        Some(
            (0..nmb_of_opponents)
                .map(|_| {
                    let index = rng.random_range(0..self.opponent_templates.len());
                    self.opponent_templates[index].clone()
                })
                .collect(),
        )
    }

    fn create_creatures_queue(&mut self) {
        self.combat_entities
            .sort_by_key(|a| (!a.is_alive(), Reverse(a.creature.combat.initiative)));
        self.currently_moving = 0;
    }

    fn turn_end(&mut self) -> Vec<Outcome> {
        self.increse_queue_index();
        let mut outcomes = Vec::new();

        if !self.is_leader_alive() {
            outcomes.push(Outcome::LeaderDied);
        }

        if !self.is_any_teammate_alive() {
            outcomes.push(Outcome::AllTeamDied);
        } else if !self.is_any_enemy_alive() {
            outcomes.push(Outcome::BattleWon);
        }

        self.prepare_current_turn();

        outcomes
    }

    fn prepare_current_turn(&mut self) {
        let Some(entity) = self.combat_entities.get(self.currently_moving) else {
            return;
        };
        let Some(brd) = self.board.as_mut() else {
            return;
        };
        brd.create_move_board(entity, &self.combat_entities);
    }

    fn is_any_enemy_alive(&self) -> bool {
        self.combat_entities
            .iter()
            .any(|entity| !entity.is_player && entity.is_alive())
    }

    fn is_any_teammate_alive(&self) -> bool {
        self.combat_entities
            .iter()
            .any(|entity| entity.is_player && entity.is_alive())
    }

    fn is_leader_alive(&self) -> bool {
        self.combat_entities.iter().any(|entity| {
            entity.is_player
                && entity.is_alive()
                && entity
                    .creature
                    .team_role
                    .contains(&shared::RoleInTeam::Leader)
        })
    }

    fn increse_queue_index(&mut self) {
        let length = self.combat_entities.len();
        if length == 0 {
            return;
        }

        for _ in 0..length {
            self.currently_moving += 1;
            if self.currently_moving >= length {
                self.create_creatures_queue();
            }
            if self.combat_entities[self.currently_moving].is_alive() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combatants_are_exposed_as_borrowed_view_data() {
        let mut engine = FightEngine::init(Vec::new());
        engine.combat_entities = vec![CombatEntity::init(Creature::default(), 3, 4, true)];

        assert_eq!(engine.board_size(), (12, 8));
        assert_eq!(engine.combatant_count(), 1);
        let combatant = engine.combatant(0).expect("combatant should be visible");
        assert_eq!(combatant.position, (3, 4));
        assert!(combatant.is_player);
        assert!(combatant.is_active);
        assert!(engine.combatant(1).is_none());
    }
}
