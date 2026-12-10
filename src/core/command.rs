/// Comandos atômicos de movimento para o jogador no grid 2D.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    MoveNorth,
    MoveSouth,
    MoveWest,
    MoveEast,
}

