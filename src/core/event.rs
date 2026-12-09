// src/core/event.rs - Tipos puros de eventos do jogo (ZERO imports de macroquad)

/// Eventos emitidos durante a simulação contínua `WorldState::tick()`.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    /// Jogador se moveu com sucesso para nova posição.
    PlayerMoved { x: i32, y: i32 },
    
    /// Movimento foi bloqueado por obstáculo ou fora dos bounds do mundo.
    MovementBlocked,
}
