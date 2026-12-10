// src/core/command.rs - Tipos puros de comando (ZERO imports de macroquad)

/// Comandos atômicos de movimento para o jogador no grid 2D.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Move o jogador uma tile para norte (cima na tela).
    MoveNorth,

    /// Move o jogador uma tile para sul (baixo na tela).
    MoveSouth,

    /// Move o jogador uma tile para oeste (esquerda na tela).
    MoveWest,

    /// Move o jogador uma tile para leste (direita na tela).
    MoveEast,
}
