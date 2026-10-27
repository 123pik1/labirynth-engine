pub enum BoardTileState {
    MeleeAttackAvailable,
    RangeAttakAvailable,
    MoveAvailable,
    OutOfMoveRange,
    /// Obstacle which cannot be walked on - must be walked around
    UnwallkableObstacle,
}
