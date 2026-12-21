/// Eventos emitidos durante a simulação contínua `WorldState::tick()`.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    PlayerMoved { x: i32, y: i32 },
    MovementBlocked,
    PortalTriggered {
        target_map_id: u8,
        target_x: i32,
        target_y: i32,
    },
}

