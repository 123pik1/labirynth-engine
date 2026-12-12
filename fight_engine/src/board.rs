use shared::{Creature, ItemKind, board_tile_state::BoardTileState};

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
        self.state_at(target_pos) == Some(BoardTileState::MoveAvailable)
    }

    /// Returns id of combat entity
    pub fn is_attack_possible(&self, target_pos: (u32, u32)) -> Option<u64> {
        match self.state_at(target_pos)? {
            BoardTileState::RangeAttakAvailable(id) => Some(id),
            BoardTileState::MeleeAttackAvailable(id) => Some(id),
            BoardTileState::MeleeAndRangedAttackAvailable(id) => Some(id),
            _ => None,
        }
    }

    pub fn is_melee_attack_possible(&self, target_pos: (u32, u32)) -> Option<u64> {
        match self.state_at(target_pos)? {
            BoardTileState::MeleeAttackAvailable(id) => Some(id),
            BoardTileState::MeleeAndRangedAttackAvailable(id) => Some(id),
            _ => None,
        }
    }

    pub fn is_ranged_attak_possible(&self, target_pos: (u32, u32)) -> Option<u64> {
        match self.state_at(target_pos)? {
            BoardTileState::RangeAttakAvailable(id) => Some(id),
            BoardTileState::MeleeAndRangedAttackAvailable(id) => Some(id),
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

    fn calculate_id(&self, pos: (u32, u32)) -> Option<usize> {
        if pos.0 >= self.board_width || pos.1 >= self.board_height {
            return None;
        }
        Some((pos.1 as usize) * self.board_width as usize + pos.0 as usize)
    }

    fn state_at(&self, pos: (u32, u32)) -> Option<BoardTileState> {
        self.current_move_board
            .get(self.calculate_id(pos)?)
            .copied()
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
        let ranged_range = curr_ent
            .creature
            .equipped_ranged_weapon
            .as_ref()
            .and_then(|item| match &item.kind {
                ItemKind::Weapon(weapon) => Some(weapon.range),
                _ => None,
            });

        for ent in all_entities {
            if ent.is_on_pos(checking_pos) {
                if ent.is_player == curr_ent.is_player {
                    return BoardTileState::FriendlyCreature;
                }

                let is_in_ranged_range = ranged_range.is_some_and(|range| {
                    self.is_pos_in_range(curr_ent.position, checking_pos, range)
                });
                return match (is_in_foot_range, is_in_ranged_range) {
                    (true, true) => BoardTileState::MeleeAndRangedAttackAvailable(ent.id),
                    (true, false) => BoardTileState::MeleeAttackAvailable(ent.id),
                    (false, true) => BoardTileState::RangeAttakAvailable(ent.id),
                    (false, false) => BoardTileState::OutOfMoveRange,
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
    use shared::{Item, WeaponStats};

    fn ranged_creature(range: u8) -> Creature {
        let mut creature = Creature::default();
        creature.combat.speed = 1;
        creature.equipped_ranged_weapon = Some(Item {
            id: "bow".to_string(),
            name: "Bow".to_string(),
            gold_value: 0,
            weight: 0,
            kind: ItemKind::Weapon(WeaponStats { damage: 1, range }),
        });
        creature
    }

    #[test]
    fn board_queries_reject_positions_outside_the_board() {
        let board = Board::init(12, 8);

        assert!(!board.is_move_possible((12, 0)));
        assert_eq!(board.is_attack_possible((u32::MAX, u32::MAX)), None);
        assert_eq!(board.is_melee_attack_possible((0, 8)), None);
        assert_eq!(board.is_ranged_attak_possible((u32::MAX, 0)), None);
    }

    #[test]
    fn ranged_attack_is_available_in_both_axes_inside_move_range() {
        let mut creature = ranged_creature(4);
        creature.combat.speed = 4;
        let player = CombatEntity::init(creature, 0, 0, true);
        let vertical_target = CombatEntity::init(Creature::default(), 0, 3, false);
        let horizontal_target = CombatEntity::init(Creature::default(), 3, 0, false);
        let entities = vec![
            player.clone(),
            vertical_target.clone(),
            horizontal_target.clone(),
        ];
        let mut board = Board::init(12, 8);

        board.create_move_board(&player, &entities);

        assert_eq!(
            board.is_melee_attack_possible(vertical_target.position),
            Some(vertical_target.id)
        );
        assert_eq!(
            board.is_ranged_attak_possible(vertical_target.position),
            Some(vertical_target.id)
        );
        assert_eq!(
            board.is_ranged_attak_possible(horizontal_target.position),
            Some(horizontal_target.id)
        );
        assert_eq!(board.is_ranged_attak_possible((0, 5)), None);
    }

    #[test]
    fn opponent_can_attack_players_but_not_other_opponents() {
        let mut opponent_creature = Creature::default();
        opponent_creature.combat.speed = 1;
        let opponent = CombatEntity::init(opponent_creature, 3, 3, false);
        let allied_opponent = CombatEntity::init(Creature::default(), 4, 3, false);
        let player = CombatEntity::init(Creature::default(), 3, 4, true);
        let entities = vec![opponent.clone(), allied_opponent, player.clone()];
        let mut board = Board::init(12, 8);

        board.create_move_board(&opponent, &entities);

        assert_eq!(board.is_melee_attack_possible((4, 3)), None);
        assert_eq!(
            board.is_melee_attack_possible(player.position),
            Some(player.id)
        );
    }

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
