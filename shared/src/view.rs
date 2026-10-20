use crate::{creature::Creature, labirynth_tiles::Tile};

pub enum SceneView<'a> {
    Labirynth {
        tiles: &'a [Tile],
        width: u32,
        height: u32,
        player_pos: (u32, u32),
    },
    Fight {
        board_width: u8,
        board_height: u8,
        createures: &'a [Creature],
    },
    Town {},
    Trap {
        difficulty: u8,
        trap_name: &'a str,
    },
}

pub struct HudView<'a> {
    pub team_members: &'a [Creature],
    pub gold: u32,
    pub log_messages: &'a [String],
}
