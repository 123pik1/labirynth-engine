pub enum Outcome {
    // No action outputs
    IllegalMove,
    UnknownCommand,
    // Player action outputs
    Attacked,
    Killed,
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
