use crate::core::command::Command;
use crate::core::event::GameEvent;
use crate::core::grid::collision::Rect;
use crate::core::grid::coords::TILE_SIZE;
use crate::core::portal::{PendingPortal, PortalSystem};

pub fn tick_portal_system(portal_system: &mut PortalSystem, player_hitbox: Rect, dt: f32) -> Option<PendingPortal> {
    portal_system.tick(dt, player_hitbox)
}

pub fn tick_player_movement(
    player: &mut crate::core::grid::collision::Player,
    grid: &crate::core::grid::tile_grid::TileGrid,
    commands: &[Command],
) -> Vec<GameEvent> {
    let mut events = Vec::new();
    for &command in commands {
        match command {
            Command::MoveNorth => {
                if !player.try_move(grid, 0, -TILE_SIZE) {
                    events.push(GameEvent::MovementBlocked);
                } else {
                    events.push(GameEvent::PlayerMoved {
                        x: player.x,
                        y: player.y,
                    });
                }
            }
            Command::MoveSouth => {
                if !player.try_move(grid, 0, TILE_SIZE) {
                    events.push(GameEvent::MovementBlocked);
                } else {
                    events.push(GameEvent::PlayerMoved {
                        x: player.x,
                        y: player.y,
                    });
                }
            }
            Command::MoveWest => {
                if !player.try_move(grid, -TILE_SIZE, 0) {
                    events.push(GameEvent::MovementBlocked);
                } else {
                    events.push(GameEvent::PlayerMoved {
                        x: player.x,
                        y: player.y,
                    });
                }
            }
            Command::MoveEast => {
                if !player.try_move(grid, TILE_SIZE, 0) {
                    events.push(GameEvent::MovementBlocked);
                } else {
                    events.push(GameEvent::PlayerMoved {
                        x: player.x,
                        y: player.y,
                    });
                }
            }
        }
    }
    events
}
