pub enum Outcome {
    // No action outputs
    IllegalMove,
    UnknownCommand,
    // Player action outputs
    Moved(u32, u32),
    AttackedWithRanged(usize),
    AttackedWithMelee(usize),
    Killed(usize),
    BattleWon,
    SpellCasted,
    // opponent moves:
    OpponentMoved,
    OpponentAttacked,
    OpponentKilled,
    OpponentCastedSpell,
    AllTeamDied,
    // General info
    FightStarted,
}
