use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use shared::Creature;

static NEXT_COMBAT_ENTITY_ID: AtomicU64 = AtomicU64::new(1);

pub struct CombatEntity {
    id: u64,
    position: (u32, u32),
    creature: Creature,
    is_player: bool,
}

impl CombatEntity {
    pub fn init(creature: Creature, x: u32, y: u32, is_player: bool) -> Self {
        Self {
            id: NEXT_COMBAT_ENTITY_ID.fetch_add(1, Relaxed),
            position: (x, y),
            creature,
            is_player,
        }
    }
}
