/// Eventos emitidos durante a simulação contínua `WorldState::tick()`.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    PlayerMoved { x: i32, y: i32 },
    MovementBlocked,
}

