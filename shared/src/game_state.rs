use serde::{Deserialize, Serialize};

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum TrapPhase {
    #[default]
    ChooseTrap,
    CheckingTrap,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum FightPhase {
    #[default]
    ChooseEnemy,
    Fighting,
    Looting,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum TownPhase {
    #[default]
    TownWandering,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum LabirynthPhase {
    #[default]
    Wandering,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum GameState {
    Trap(TrapPhase),
    Fight(FightPhase),
    Town(TownPhase),
    Labirynth(LabirynthPhase),
    Defeat,
}

impl Default for GameState {
    fn default() -> Self {
        GameState::Town(TownPhase::TownWandering)
    }
}
