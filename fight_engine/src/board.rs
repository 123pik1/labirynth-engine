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
