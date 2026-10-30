pub enum Outcome {
    Trap,
    Encounter,
    TrapAndEncounter,
    Exit,
    Entered,
    CommandUknown,

    // No action outputs
    IllegalMove,
    UnknownCommand,
    // Player action outputs
    Moved(u32, u32),
    // Player action outputs in fight engine
    AttackedWithRanged(usize),
    AttackedWithMelee(usize),
    Killed(usize),
    BattleWon,
    SpellCasted,
    // opponent moves in fight:
    OpponentMoved,
    OpponentAttacked,
    OpponentKilled,
    OpponentCastedSpell,
    AllTeamDied,

    // General info
    FightStarted,
    ExitedLabirynth,
}
