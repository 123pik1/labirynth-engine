use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use shared::Creature;

static NEXT_COMBAT_ENTITY_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct CombatEntity {
    pub id: u64,
    pub position: (u32, u32),
    pub creature: Creature,
    pub is_player: bool,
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

    pub fn is_on_pos(&self, position: (u32, u32)) -> bool {
        position.0 == self.position.0 && position.1 == self.position.1
    }

    pub fn is_alive(&self) -> bool {
        self.creature.is_alive()
    }

    /// It does not validate targed position
    pub fn move_to(&mut self, position: (u32, u32)) {
        self.position.0 = position.0;
        self.position.1 = position.1;
    }

    pub fn get_damage(&mut self, dmg: i32) {
        self.creature.combat.hp -= dmg;
    }

    pub fn attack(&mut self, entity_attacked: &mut CombatEntity) {
        entity_attacked.being_attacked(self, 1, false);
    }

    pub fn being_attacked(
        &mut self,
        attacking_entity: &mut CombatEntity,
        damage: i32,
        is_counterstrike: bool,
    ) {
        self.get_damage(damage);
        /*
        if !self.is_alive() {
            return;
        }*/
        // There would be counterstrike logic
    }
}
