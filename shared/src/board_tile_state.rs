#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum BoardTileState {
    /// Id of combat entity - struct implemented in fight engine
    MeleeAttackAvailable(u64),
    /// Id of combat entity - both melee and ranged attacks are possible
    MeleeAndRangedAttackAvailable(u64),
    /// Id of combat entity - struct implemented in fight engine
    RangeAttakAvailable(u64),
    MoveAvailable,
    OutOfMoveRange,
    /// Obstacle which cannot be walked on - must be walked around
    UnwallkableObstacle,
    CurrentEntity,
    FriendlyCreature,
}
