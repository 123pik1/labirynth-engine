use shared::{Creature, board_tile_state::BoardTileState};

use crate::combat_entity::CombatEntity;

pub struct Board {
    /// 0 - walkable, -[x] -> hard terrain with x cost, 1 - unwalkable
    /// It is only terrain - does not contain information about players position
    board_tiles: Vec<i32>,
    /// Buffer for current move - contains position of creatures
    current_move_board: Vec<BoardTileState>,
    board_width: u32,
    board_height: u32,
}

impl Board {
    pub fn init(width: u32, height: u32) -> Self {
        Self {
            board_tiles: Self::create_board(width, height),
            current_move_board: Vec::with_capacity(width as usize * height as usize),
            board_width: width,
            board_height: height,
        }
    }

    pub fn is_move_possible(&self, target_pos: (u32, u32)) -> bool {
        self.current_move_board[self.calculate_id(target_pos)] == BoardTileState::MoveAvailable
    }

    /// Returns id of combat entity
    pub fn is_attack_possible(&self, target_pos: (u32, u32)) -> Option<u64> {
        match self.current_move_board[self.calculate_id(target_pos)] {
            BoardTileState::RangeAttakAvailable(id) => Some(id),
            BoardTileState::MeleeAttackAvailable(id) => Some(id),
            _ => None,
        }
    }

    pub fn is_melee_attack_possible(&self, target_pos: (u32, u32)) -> Option<u64> {
        match self.current_move_board[self.calculate_id(target_pos)] {
            BoardTileState::MeleeAttackAvailable(id) => Some(id),
            _ => None,
        }
    }

    pub fn is_ranged_attak_possible(&self, target_pos: (u32, u32)) -> Option<u64> {
        match self.current_move_board[self.calculate_id(target_pos)] {
            BoardTileState::RangeAttakAvailable(id) => Some(id),
            _ => None,
        }
    }

    /// Adjancent means if it one tile above, one tile below, one tile right, one tile left or one
    /// tile in cross
    pub fn is_adjancent(source_pos: (u32, u32), target_pos: (u32, u32)) -> bool {
        source_pos
            .0
            .saturating_sub(target_pos.0)
            .max(target_pos.0.saturating_sub(source_pos.0))
            <= 1
            && source_pos
                .1
                .saturating_sub(target_pos.1)
                .max(target_pos.1.saturating_sub(source_pos.1))
                <= 1
    }

    /// Create board with size
    /// Currently simple "placeholder"
    pub(crate) fn create_board(width: u32, height: u32) -> Vec<i32> {
        vec![0; (width * height) as usize]
    }

    fn calculate_distance(&self, start_pos: (u32, u32), target_pos: (u32, u32)) -> f32 {
        let dx = f64::from(start_pos.0.abs_diff(target_pos.0));
        let dy = f64::from(start_pos.1.abs_diff(target_pos.1));
        // Safe distance calculation
        dx.hypot(dy) as f32
    }

    fn is_pos_in_range(&self, start_pos: (u32, u32), target_pos: (u32, u32), speed: u8) -> bool {
        self.calculate_distance(start_pos, target_pos) <= speed as f32
    }

    fn calculate_id(&self, pos: (u32, u32)) -> usize {
        (pos.1 * self.board_width + pos.0) as usize
    }

    fn calculate_pos_from_id(&self, id: usize) -> (u32, u32) {
        (id as u32 % self.board_width, id as u32 / self.board_width)
    }

    fn set_state_depending_on(
        &self,
        curr_ent: &CombatEntity,
        all_entities: &[CombatEntity],
        tile_index: usize,
    ) -> BoardTileState {
        let checking_pos = self.calculate_pos_from_id(tile_index);

        if curr_ent.is_on_pos(checking_pos) {
            return BoardTileState::CurrentEntity;
        }

        let is_in_foot_range = self.is_pos_in_range(
            curr_ent.position,
            checking_pos,
            curr_ent.creature.combat.speed,
        );

        for ent in all_entities {
            if ent.is_on_pos(checking_pos) {
                return match ent.is_player {
                    true => BoardTileState::PlayerCreature,
                    false => {
                        if is_in_foot_range {
                            BoardTileState::MeleeAttackAvailable(ent.id)
                        } else if curr_ent.creature.equipped_ranged_weapon.is_some() {
                            BoardTileState::RangeAttakAvailable(ent.id)
                        } else {
                            BoardTileState::OutOfMoveRange
                        }
                    }
                };
            }
        }

        if is_in_foot_range {
            return BoardTileState::MoveAvailable;
        }

        BoardTileState::OutOfMoveRange
    }

    /// Creates move board
    pub fn create_move_board(&mut self, curr_ent: &CombatEntity, all_entities: &[CombatEntity]) {
        // Clear current board without losing capacity
        self.current_move_board.clear();
        for (index, tile_val) in self.board_tiles.iter().enumerate() {
            match *tile_val {
                n if n > 0 => self
                    .current_move_board
                    .push(BoardTileState::UnwallkableObstacle),
                _ => self.current_move_board.push(self.set_state_depending_on(
                    curr_ent,
                    all_entities,
                    index,
                )),
            }
        }
    }

    /// For now simple placing the teams
    /// TODO: To verify obstacles there
    pub fn place_creatures(
        &mut self,
        player_team: Vec<Creature>,
        opponent_team: Vec<Creature>,
    ) -> Vec<CombatEntity> {
        let mut entities: Vec<CombatEntity> = Vec::new();
        let mut x = 0;
        for (y, creature) in player_team.into_iter().enumerate() {
            entities.push(CombatEntity::init(
                creature,
                x,
                y as u32 % self.board_height,
                true,
            ));
            if y as u32 % self.board_height >= self.board_height - 1 {
                x += 1;
            }
        }
        x = 0;
        for (y, creature) in opponent_team.into_iter().enumerate() {
            entities.push(CombatEntity::init(
                creature,
                self.board_width - 1 - x,
                y as u32 % self.board_height,
                false,
            ));
            if y as u32 % self.board_height >= self.board_height - 1 {
                x += 1;
            }
        }
        entities
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_symmetric_and_handles_max_coordinates() {
        let board = Board::init(12, 8);

        assert_eq!(board.calculate_distance((1, 2), (4, 6)), 5.0);
        assert_eq!(board.calculate_distance((4, 6), (1, 2)), 5.0);
        assert!(
            board
                .calculate_distance((0, 0), (u32::MAX, u32::MAX))
                .is_finite()
        );
    }
}
