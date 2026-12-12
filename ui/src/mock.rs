use shared::{
    ArmorStats, CombatStats, CombatantView, ConsumableEffect, Creature, FightSceneView, Item,
    ItemKind, RoleInTeam, Tile, TileKind, TrapSkills, WeaponStats,
    labirynth_tiles::{Chamber, Corridor},
};

pub struct MockFightView<'a> {
    board_width: u32,
    board_height: u32,
    team: &'a [Creature],
    enemies: &'a [Creature],
}

impl<'a> MockFightView<'a> {
    pub fn new(
        board_width: u32,
        board_height: u32,
        team: &'a [Creature],
        enemies: &'a [Creature],
    ) -> Self {
        Self {
            board_width,
            board_height,
            team,
            enemies,
        }
    }
}

impl FightSceneView for MockFightView<'_> {
    fn board_size(&self) -> (u32, u32) {
        (self.board_width, self.board_height)
    }

    fn combatant_count(&self) -> usize {
        self.team.len() + self.enemies.len()
    }

    fn combatant(&self, index: usize) -> Option<CombatantView<'_>> {
        if index < self.team.len() {
            Some(CombatantView {
                creature: &self.team[index],
                position: (1, index as u32 * 2),
                is_player: true,
                is_active: index == 0,
            })
        } else {
            let enemy_index = index - self.team.len();
            Some(CombatantView {
                creature: self.enemies.get(enemy_index)?,
                position: (
                    self.board_width.saturating_sub(2),
                    enemy_index as u32 * 2 + 1,
                ),
                is_player: false,
                is_active: index == 0,
            })
        }
    }
}

pub fn create_mock_team() -> Vec<Creature> {
    vec![
        Creature {
            id: 1,
            name: "Sir Valen".to_string(),
            level: 3,
            exp: 420,
            combat: CombatStats {
                hp: 85,
                max_hp: 100,
                base_attack: 18,
                base_defense: 12,
                initiative: 8,
                speed: 4,
            },
            trap_skills: TrapSkills {
                disarm_trap: 15,
                perception: 25,
            },
            equipped_weapon: Some(Item {
                id: "w1".to_string(),
                name: "Steel Longsword".to_string(),
                gold_value: 120,
                weight: 5,
                kind: ItemKind::Weapon(WeaponStats {
                    damage: 15,
                    range: 1,
                }),
            }),
            equipped_ranged_weapon: None,
            equipped_armor: Some(Item {
                id: "a1".to_string(),
                name: "Plate Mail".to_string(),
                gold_value: 200,
                weight: 20,
                kind: ItemKind::Armor(ArmorStats { defense: 10 }),
            }),
            team_role: vec![RoleInTeam::Leader],
        },
        Creature {
            id: 2,
            name: "Lyra Shadowfoot".to_string(),
            level: 3,
            exp: 390,
            combat: CombatStats {
                hp: 60,
                max_hp: 65,
                base_attack: 16,
                base_defense: 6,
                initiative: 15,
                speed: 7,
            },
            trap_skills: TrapSkills {
                disarm_trap: 85,
                perception: 90,
            },
            equipped_weapon: Some(Item {
                id: "w2".to_string(),
                name: "Twin Stiletto".to_string(),
                gold_value: 110,
                weight: 2,
                kind: ItemKind::Weapon(WeaponStats {
                    damage: 12,
                    range: 1,
                }),
            }),
            equipped_ranged_weapon: None,
            equipped_armor: Some(Item {
                id: "a2".to_string(),
                name: "Shadow Leather".to_string(),
                gold_value: 90,
                weight: 4,
                kind: ItemKind::Armor(ArmorStats { defense: 4 }),
            }),
            team_role: vec![RoleInTeam::default()],
        },
        Creature {
            id: 3,
            name: "Archmage Elion".to_string(),
            level: 3,
            exp: 450,
            combat: CombatStats {
                hp: 42,
                max_hp: 50,
                base_attack: 24,
                base_defense: 4,
                initiative: 10,
                speed: 5,
            },
            trap_skills: TrapSkills {
                disarm_trap: 20,
                perception: 65,
            },
            equipped_weapon: Some(Item {
                id: "w3".to_string(),
                name: "Crystal Staff".to_string(),
                gold_value: 250,
                weight: 3,
                kind: ItemKind::Weapon(WeaponStats {
                    damage: 20,
                    range: 4,
                }),
            }),
            equipped_ranged_weapon: None,
            equipped_armor: Some(Item {
                id: "a3".to_string(),
                name: "Robe of Insight".to_string(),
                gold_value: 130,
                weight: 2,
                kind: ItemKind::Armor(ArmorStats { defense: 3 }),
            }),
            team_role: vec![RoleInTeam::default()],
        },
        Creature {
            id: 4,
            name: "Sister Teresa".to_string(),
            level: 2,
            exp: 280,
            combat: CombatStats {
                hp: 70,
                max_hp: 75,
                base_attack: 10,
                base_defense: 8,
                initiative: 9,
                speed: 4,
            },
            trap_skills: TrapSkills {
                disarm_trap: 30,
                perception: 50,
            },
            equipped_weapon: Some(Item {
                id: "w4".to_string(),
                name: "Blessed Mace".to_string(),
                gold_value: 95,
                weight: 6,
                kind: ItemKind::Weapon(WeaponStats {
                    damage: 11,
                    range: 1,
                }),
            }),
            equipped_ranged_weapon: None,
            equipped_armor: Some(Item {
                id: "a4".to_string(),
                name: "Chainmail Vest".to_string(),
                gold_value: 140,
                weight: 12,
                kind: ItemKind::Armor(ArmorStats { defense: 7 }),
            }),
            team_role: vec![RoleInTeam::default()],
        },
    ]
}

pub fn create_mock_enemies() -> Vec<Creature> {
    vec![
        Creature {
            id: 101,
            name: "Goblin Raider".to_string(),
            level: 2,
            exp: 40,
            combat: CombatStats {
                hp: 35,
                max_hp: 35,
                base_attack: 11,
                base_defense: 4,
                initiative: 11,
                speed: 6,
            },
            trap_skills: TrapSkills::default(),
            equipped_weapon: Some(Item {
                id: "ew1".to_string(),
                name: "Rusty Scimitar".to_string(),
                gold_value: 15,
                weight: 3,
                kind: ItemKind::Weapon(WeaponStats {
                    damage: 8,
                    range: 1,
                }),
            }),
            equipped_ranged_weapon: None,
            equipped_armor: None,
            team_role: vec![],
        },
        Creature {
            id: 102,
            name: "Cave Troll".to_string(),
            level: 4,
            exp: 150,
            combat: CombatStats {
                hp: 95,
                max_hp: 120,
                base_attack: 22,
                base_defense: 10,
                initiative: 5,
                speed: 3,
            },
            trap_skills: TrapSkills::default(),
            equipped_weapon: Some(Item {
                id: "ew2".to_string(),
                name: "Great Stone Club".to_string(),
                gold_value: 40,
                weight: 25,
                kind: ItemKind::Weapon(WeaponStats {
                    damage: 18,
                    range: 1,
                }),
            }),
            equipped_ranged_weapon: None,
            equipped_armor: None,
            team_role: vec![],
        },
        Creature {
            id: 103,
            name: "Dark Cultist".to_string(),
            level: 3,
            exp: 80,
            combat: CombatStats {
                hp: 45,
                max_hp: 45,
                base_attack: 16,
                base_defense: 3,
                initiative: 12,
                speed: 5,
            },
            trap_skills: TrapSkills::default(),
            equipped_weapon: Some(Item {
                id: "ew3".to_string(),
                name: "Ritual Dagger".to_string(),
                gold_value: 35,
                weight: 2,
                kind: ItemKind::Weapon(WeaponStats {
                    damage: 14,
                    range: 2,
                }),
            }),
            equipped_ranged_weapon: None,
            equipped_armor: None,
            team_role: vec![],
        },
    ]
}

pub fn create_mock_inventory() -> Vec<Item> {
    vec![
        Item {
            id: "inv1".to_string(),
            name: "Health Potion".to_string(),
            gold_value: 25,
            weight: 1,
            kind: ItemKind::Consumable(ConsumableEffect::HealHp(35)),
        },
        Item {
            id: "inv2".to_string(),
            name: "Mana Draught".to_string(),
            gold_value: 30,
            weight: 1,
            kind: ItemKind::Consumable(ConsumableEffect::RestoreMana(25)),
        },
        Item {
            id: "inv3".to_string(),
            name: "Runic Broadsword".to_string(),
            gold_value: 180,
            weight: 6,
            kind: ItemKind::Weapon(WeaponStats {
                damage: 22,
                range: 1,
            }),
        },
        Item {
            id: "inv4".to_string(),
            name: "Elven Cloak".to_string(),
            gold_value: 120,
            weight: 2,
            kind: ItemKind::Armor(ArmorStats { defense: 5 }),
        },
        Item {
            id: "inv5".to_string(),
            name: "Dungeon Key".to_string(),
            gold_value: 50,
            weight: 1,
            kind: ItemKind::Quest,
        },
    ]
}

pub fn create_mock_tiles(w: u32, h: u32) -> Vec<Tile> {
    let mut tiles = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let is_chamber =
                (x > 2 && x < 6 && y > 2 && y < 6) || (x > 8 && x < 12 && y > 4 && y < 8);
            let kind = if is_chamber {
                TileKind::Chamber(Chamber {})
            } else {
                TileKind::Corridor(Corridor {})
            };

            // Open passage logic
            let up = y > 0 && ((x % 2 == 0) || is_chamber);
            let down = y < h - 1 && ((x % 2 == 0) || is_chamber);
            let left = x > 0 && ((y % 2 == 0) || is_chamber);
            let right = x < w - 1 && ((y % 2 == 0) || is_chamber);

            tiles.push(Tile {
                kind,
                visited: (x as i32 - 4).abs() + (y as i32 - 4).abs() <= 6,
                up,
                down,
                left,
                right,
            });
        }
    }
    tiles
}
