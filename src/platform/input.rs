use crate::core::{command::Command, grid::collision::Direction};
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy)]
struct KeyState {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

/// Lê o estado atual das teclas (pressionadas no frame) e retorna um vetor de comandos.
pub fn poll_commands() -> Vec<Command> {
    let state = read_key_state();

    if state.up {
        return vec![Command::MoveNorth];
    } else if state.down {
        return vec![Command::MoveSouth];
    } else if state.left {
        return vec![Command::MoveWest];
    } else if state.right {
        return vec![Command::MoveEast];
    }

    Vec::new()
}

fn read_key_state() -> KeyState {
    let up = is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up);
    let down = is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down);
    let left = is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left);
    let right = is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right);

    KeyState {
        up,
        down,
        left,
        right,
    }
}

/// Lê o estado atual das teclas e retorna a direção do jogador.
pub fn read_movement_input() -> Option<Direction> {
    let state = read_key_state();

    match (state.up, state.down, state.left, state.right) {
        (true, false, false, false) => Some(Direction::North),
        (false, true, false, false) => Some(Direction::South),
        (false, false, true, false) => Some(Direction::West),
        (false, false, false, true) => Some(Direction::East),
        _ => None,
    }
}
