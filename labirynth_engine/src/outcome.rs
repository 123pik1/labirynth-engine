pub enum StepOutcome {
    Moved { new_pos: (u32, u32) },
    IllegalMove,
    Trap,
    Encounter,
    TrapAndEncounter,
    ExitReached,
}
