use crate::item::Item;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CombatStats {
    pub hp: i32,
    pub max_hp: i32,
    pub base_attack: i32,
    pub base_defense: i32,
    pub initiative: i32,
    pub speed: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TrapSkills {
    pub disarm_trap: u8,
    pub perception: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RoleInTeam {
    Leader,
    TrapResolver,
    #[default]
    NotSpecial,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Creature {
    pub id: u64,
    pub name: String,
    pub level: u8,
    pub exp: u32,
    pub combat: CombatStats,
    pub trap_skills: TrapSkills,
    pub equipped_weapon: Option<Item>,
    pub equipped_ranged_weapon: Option<Item>,
    pub equipped_armor: Option<Item>,
    pub team_role: Vec<RoleInTeam>,
}

impl Creature {
    pub fn is_alive(&self) -> bool {
        self.combat.hp > 0
    }
}
