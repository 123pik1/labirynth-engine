use crate::{creature::Creature, labirynth_tiles::Tile};

pub struct CombatantView<'a> {
    pub creature: &'a Creature,
    pub position: (u32, u32),
    pub is_player: bool,
    pub is_active: bool,
}

pub trait FightSceneView {
    fn board_size(&self) -> (u32, u32);
    fn combatant_count(&self) -> usize;
    fn combatant(&self, index: usize) -> Option<CombatantView<'_>>;
}

pub enum SceneView<'a> {
    Labirynth {
        tiles: &'a [Tile],
        width: u32,
        height: u32,
        player_pos: (u32, u32),
    },
    Fight {
        view: &'a dyn FightSceneView,
    },
    Town {},
    Trap {
        difficulty: u8,
        trap_name: &'a str,
    },
    Defeat,
}

pub struct HudView<'a> {
    pub team_members: &'a [Creature],
    pub gold: u32,
    pub log_messages: &'a [String],
}
