#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Outcome {
    // Labirynt exploration outputs
    /// Team felt into a trap
    Trap,
    /// Team encountered enemies
    Encounter,
    /// Team exited labirynth
    EnteredLabirynth,

    // No action outputs
    /// It was known command but executing this command now would be illegal
    IllegalMove,
    /// Unknown command for specific state/engine
    CommandUknown,
    // Player action outputs
    Moved(u32, u32),
    // Player action outputs in fight engine
    /// Player attacked with ranked weapon the opponent with this id
    AttackedWithRanged(usize),
    /// Player attacked opponent with this id
    AttackedWithMelee(usize),
    /// Player killed opponent (id of opponent)
    Killed(usize),
    /// All eneemies were defeated and at least one troop lives
    BattleWon,
    /// Player casted a spell with this id
    SpellCasted(usize),

    // opponent moves in fight:
    /// Opponent changed position (x,y)
    OpponentMoved(u32, u32),
    /// Opponent attacked player's troop (id of troop)
    OpponentAttackedWithMelee(usize),
    /// Opponent attacked with ranged player's troop with this id
    OpponentAttackedWithRanged(usize),
    /// Opoonent killed player's troop (id of troop)
    OpponentKilled(usize),
    /// Opponent casted a spell with this id
    OpponentCastedSpell(usize),
    /// Everyone from team died
    AllTeamDied,
    /// Leader died - potiential early end of game
    LeaderDied,

    // General info
    /// Fight started - initialized in fight engine
    FightStarted,
    /// Team exited labirynth
    ExitedLabirynth,

    /// Trap was finished
    TrapFinished,
}
