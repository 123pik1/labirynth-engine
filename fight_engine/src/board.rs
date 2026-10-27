use shared::{Creature, Team, board_tile_state::BoardTileState};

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
            current_move_board: Vec::new(),
            board_width: width,
            board_height: height,
        }
    }

    /// Create board with size
    /// Currently simple "placeholder"
    pub(crate) fn create_board(width: u32, height: u32) -> Vec<i32> {
        vec![0; (width * height) as usize]
    }

    /// For now simple placing the teams
    pub fn place_creatures(
        &mut self,
        player_team: Vec<Creature>,
        opponent_team: Vec<Creature>,
    ) -> Vec<CombatEntity> {
        let mut entities: Vec<CombatEntity> = Vec::new();
        for (y, creature) in player_team.iter().enumerate() {
            entities.push(CombatEntity::init(creature.clone(), 0, y as u32, true));
        }
        for (y, creature) in opponent_team.iter().enumerate() {
            entities.push(CombatEntity::init(
                creature.clone(),
                self.board_width - 1,
                y as u32,
                false,
            ));
        }
        entities
    }
}
