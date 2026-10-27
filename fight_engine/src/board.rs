use shared::{Creature, Team, board_tile_state::BoardTileState};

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
        let mut board_tiles = Vec::new();
        for _ in 0..width * height {
            board_tiles.push(0);
        }
        board_tiles
    }
}
