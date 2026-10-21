use serde::{Deserialize, Serialize};

use crate::{Positon, creature::Creature, item::Item};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Team {
    pub members: Vec<Creature>,
    pub inventory: Vec<Item>,
    pub gold: u32,
    pub max_inventory_size: u64,
    pub labirynth_position: Positon,
}

impl Team {
    pub fn new(members: Vec<Creature>, starting_gold: u32, max_inventory_size: u64) -> Self {
        Self {
            members,
            inventory: Vec::new(),
            gold: starting_gold,
            max_inventory_size,
            labirynth_position: Positon::default(),
        }
    }
}
