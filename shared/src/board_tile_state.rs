pub enum BoardTileState {
    MoveAvailable,
    OutOfMoveRange,
    /// id of opponent
    Opponent(u32),
    /// id of teammate
    Teammate(u32),
    /// How much move points it will take
    HardTerrain(u32),
    /// Obstacle which cannot be walked on - must be walked around
    UnwallkableObstacle,
}
