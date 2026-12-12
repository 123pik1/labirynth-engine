use serde::{Deserialize, Serialize};

use crate::{Difficulty, Team};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize, Serialize)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
pub enum Command {
    Move(Direction),

    // Pause or unpause
    Pause,
    // Click on something not on button - but sth in a grid
    Click(u16, u16),
    AttackMelee(u16, u16, Direction),
    RightClick(u16, u16),
    Interact,
    Confirm,
    Cancel,
    Wait,
    Defend,
    EnemyMove,
    // Id of spell
    CastSpell(u16),
    // Labirynth id
    EnterLabirynth(u16),
    ExitLabirynth,

    // initiate fight
    EnterFight(Team, Difficulty),
}
