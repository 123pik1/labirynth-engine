use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fmt, fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, de::DeserializeOwned};
use shared::{
    CombatStats, Creature, Difficulty, Item, ItemKind, RoleInTeam, Team, TrapSkills, WeaponStats,
};

pub struct GameData {
    pub player_team: Team,
    pub opponent_templates: Vec<Creature>,
    pub labirynth_difficulty: Difficulty,
    pub fight_difficulty: Difficulty,
    pub trap_difficulty: u8,
}

#[derive(Debug)]
pub enum GameDataError {
    Read {
        path: PathBuf,
        source: io::Error,
    },
    Parse {
        path: PathBuf,
        source: serde_yaml_ng::Error,
    },
    Invalid(String),
}

impl fmt::Display for GameDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => {
                write!(f, "could not read {}: {source}", path.display())
            }
            Self::Parse { path, source } => {
                write!(f, "could not parse {}: {source}", path.display())
            }
            Self::Invalid(message) => write!(f, "invalid game data: {message}"),
        }
    }
}

impl Error for GameDataError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Parse { source, .. } => Some(source),
            Self::Invalid(_) => None,
        }
    }
}

pub fn load_game_data(data_dir: impl AsRef<Path>) -> Result<GameData, GameDataError> {
    let data_dir = data_dir.as_ref();
    let settings_path = data_dir.join("general_game_settings.yaml");
    let settings: GeneralSettingsFile = read_yaml(&settings_path)?;

    let weapons_path = data_dir.join("weapons.yaml");
    let weapons_file: WeaponsFile = read_yaml(&weapons_path)?;
    let weapons = load_weapons(weapons_file, &weapons_path)?;

    let characters_path = data_dir.join("characters.yaml");
    let characters_file: CharacterCatalog = read_yaml(&characters_path)?;
    let characters = load_entities(characters_file.characters, "characters", &weapons)?;

    let creatures_path = data_dir.join("creatures.yaml");
    let creatures_file: CreatureCatalog = read_yaml(&creatures_path)?;
    let opponent_templates = load_entities(creatures_file.creatures, "creatures", &weapons)?;
    if opponent_templates.is_empty() {
        return Err(GameDataError::Invalid(
            "creatures.yaml must define at least one creature".to_string(),
        ));
    }

    let team_path = data_dir.join(&settings.defaults.default_team);
    let team_file: TeamFile = read_yaml(&team_path)?;
    if team_file.members.is_empty() {
        return Err(GameDataError::Invalid(format!(
            "{} must list at least one character",
            team_path.display()
        )));
    }

    let mut member_ids = HashSet::new();
    let mut members = Vec::with_capacity(team_file.members.len());
    for id in team_file.members {
        if !member_ids.insert(id) {
            return Err(GameDataError::Invalid(format!(
                "{} lists character id {id} more than once",
                team_path.display()
            )));
        }
        let character = characters
            .iter()
            .find(|character| character.id == id)
            .ok_or_else(|| {
                GameDataError::Invalid(format!(
                    "{} references unknown character id {id}",
                    team_path.display()
                ))
            })?;
        members.push(character.clone());
    }

    if team_file.inventory.len() as u64 > team_file.max_inventory_size {
        return Err(GameDataError::Invalid(format!(
            "{} has more starting inventory items than max_inventory_size",
            team_path.display()
        )));
    }
    let inventory = team_file
        .inventory
        .iter()
        .map(|id| {
            weapons
                .get(id)
                .map(|weapon| weapon.item.clone())
                .ok_or_else(|| {
                    GameDataError::Invalid(format!(
                        "{} references unknown weapon id {id}",
                        team_path.display()
                    ))
                })
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut player_team = Team::new(members, team_file.gold, team_file.max_inventory_size);
    player_team.inventory = inventory;

    Ok(GameData {
        player_team,
        opponent_templates,
        labirynth_difficulty: settings.defaults.labirynth_difficulty.into(),
        fight_difficulty: settings.defaults.fight_difficulty.into(),
        trap_difficulty: settings.defaults.trap_difficulty,
    })
}

fn read_yaml<T: DeserializeOwned>(path: &Path) -> Result<T, GameDataError> {
    let contents = fs::read_to_string(path).map_err(|source| GameDataError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    serde_yaml_ng::from_str(&contents).map_err(|source| GameDataError::Parse {
        path: path.to_path_buf(),
        source,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GeneralSettingsFile {
    defaults: GeneralSettings,
    #[serde(default, rename = "settings")]
    _settings: Option<serde_yaml_ng::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GeneralSettings {
    labirynth_difficulty: ConfigDifficulty,
    fight_difficulty: ConfigDifficulty,
    trap_difficulty: u8,
    default_team: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum ConfigDifficulty {
    Easy,
    Medium,
    Hard,
}

impl From<ConfigDifficulty> for Difficulty {
    fn from(value: ConfigDifficulty) -> Self {
        match value {
            ConfigDifficulty::Easy => Self::Easy,
            ConfigDifficulty::Medium => Self::Medium,
            ConfigDifficulty::Hard => Self::Hard,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeaponsFile {
    defaults: WeaponDefaults,
    weapons: Vec<WeaponTemplate>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeaponDefaults {
    range: WeaponCategory,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum WeaponCategory {
    Melee,
    Ranged,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeaponTemplate {
    id: String,
    name: String,
    damage: i32,
    attack_range: u8,
    #[serde(default)]
    range: Option<WeaponCategory>,
    gold_value: u32,
    weight: u64,
}

struct LoadedWeapon {
    item: Item,
    category: WeaponCategory,
}

fn load_weapons(
    file: WeaponsFile,
    path: &Path,
) -> Result<HashMap<String, LoadedWeapon>, GameDataError> {
    let mut weapons = HashMap::new();
    for weapon in file.weapons {
        if weapon.id.trim().is_empty() || weapon.name.trim().is_empty() {
            return Err(GameDataError::Invalid(format!(
                "{} contains a weapon with an empty id or name",
                path.display()
            )));
        }
        if weapon.damage < 0 || weapon.attack_range == 0 {
            return Err(GameDataError::Invalid(format!(
                "weapon '{}' must have non-negative damage and attack_range greater than zero",
                weapon.id
            )));
        }
        let category = weapon.range.unwrap_or(file.defaults.range);
        let id = weapon.id;
        if weapons
            .insert(
                id.clone(),
                LoadedWeapon {
                    category,
                    item: Item {
                        id: id.clone(),
                        name: weapon.name,
                        gold_value: weapon.gold_value,
                        weight: weapon.weight,
                        kind: ItemKind::Weapon(WeaponStats {
                            damage: weapon.damage,
                            range: weapon.attack_range,
                        }),
                    },
                },
            )
            .is_some()
        {
            return Err(GameDataError::Invalid(format!(
                "{} defines weapon id '{id}' more than once",
                path.display()
            )));
        }
    }
    Ok(weapons)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterCatalog {
    characters: Vec<EntityTemplate>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreatureCatalog {
    creatures: Vec<EntityTemplate>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntityTemplate {
    id: u64,
    name: String,
    level: u8,
    #[serde(default)]
    exp: u32,
    combat: CombatStats,
    trap_skills: TrapSkills,
    #[serde(default)]
    melee_weapon: Option<String>,
    #[serde(default)]
    ranged_weapon: Option<String>,
    #[serde(default)]
    team_role: Vec<RoleInTeam>,
}

fn load_entities(
    templates: Vec<EntityTemplate>,
    catalog_name: &str,
    weapons: &HashMap<String, LoadedWeapon>,
) -> Result<Vec<Creature>, GameDataError> {
    let mut ids = HashSet::new();
    let mut entities = Vec::with_capacity(templates.len());
    for template in templates {
        if template.name.trim().is_empty() {
            return Err(GameDataError::Invalid(format!(
                "{catalog_name}.yaml contains an entity with an empty name"
            )));
        }
        if template.combat.max_hp <= 0
            || template.combat.hp <= 0
            || template.combat.hp > template.combat.max_hp
        {
            return Err(GameDataError::Invalid(format!(
                "{catalog_name}.yaml entity '{}' must have hp in 1..=max_hp",
                template.name
            )));
        }

        let melee_weapon = resolve_weapon(
            template.melee_weapon.as_deref(),
            WeaponCategory::Melee,
            weapons,
            catalog_name,
            &template.name,
        )?;
        let ranged_weapon = resolve_weapon(
            template.ranged_weapon.as_deref(),
            WeaponCategory::Ranged,
            weapons,
            catalog_name,
            &template.name,
        )?;

        let id = template.id;
        let creature = Creature {
            id,
            name: template.name,
            level: template.level,
            exp: template.exp,
            combat: template.combat,
            trap_skills: template.trap_skills,
            equipped_weapon: melee_weapon,
            equipped_ranged_weapon: ranged_weapon,
            equipped_armor: None,
            team_role: template.team_role,
        };
        if !ids.insert(id) {
            return Err(GameDataError::Invalid(format!(
                "{catalog_name}.yaml defines entity id {id} more than once"
            )));
        }
        entities.push(creature);
    }
    Ok(entities)
}

fn resolve_weapon(
    id: Option<&str>,
    expected_category: WeaponCategory,
    weapons: &HashMap<String, LoadedWeapon>,
    catalog_name: &str,
    entity_name: &str,
) -> Result<Option<Item>, GameDataError> {
    let Some(id) = id else {
        return Ok(None);
    };
    let weapon = weapons.get(id).ok_or_else(|| {
        GameDataError::Invalid(format!(
            "{catalog_name}.yaml entity '{entity_name}' references unknown weapon '{id}'"
        ))
    })?;
    if weapon.category != expected_category {
        return Err(GameDataError::Invalid(format!(
            "{catalog_name}.yaml entity '{entity_name}' uses weapon '{id}' in the wrong slot"
        )));
    }
    Ok(Some(weapon.item.clone()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TeamFile {
    members: Vec<u64>,
    #[serde(default)]
    inventory: Vec<String>,
    gold: u32,
    max_inventory_size: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_default_team_and_entity_templates() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data");
        let game_data = load_game_data(&data_dir).expect("default game data should be valid");

        assert_eq!(game_data.player_team.members.len(), 3);
        assert!(!game_data.opponent_templates.is_empty());
        assert_eq!(game_data.fight_difficulty, Difficulty::Medium);
        assert_eq!(game_data.labirynth_difficulty, Difficulty::Medium);
    }
}
