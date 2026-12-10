// src/platform/input.rs - Leitura de input do teclado (ÚNICA camada com macroquad além main.rs)

use crate::core::{command::Command, grid::collision::Direction};
use macroquad::prelude::*;

/// Estado consolidado das teclas WASD/setas para evitar duplicação.
#[derive(Debug, Clone, Copy)]
struct KeyState {
    up: bool,   // W ou Up
    down: bool, // S ou Down  
    left: bool, // A ou Left
    right: bool,// D ou Right
}

/// Lê o estado atual das teclas e retorna um vetor de comandos.
pub fn poll_commands() -> Vec<Command> {
    // Leitura não-mutável do teclado via macroquad
    let state = read_key_state();

    // Converte input para comandos de movimento (apenas um comando por frame, prioridade: último pressionado)
    if state.up {
        return vec![Command::MoveNorth];
    } else if state.down {
        return vec![Command::MoveSouth];
    } else if state.left {
        return vec![Command::MoveWest];
    } else if state.right {
        return vec![Command::MoveEast];
    }

    // Sem input válido, retorna vetor vazio (jogador não se move)
    Vec::new()
}

/// Lê o estado das 4 direções do teclado (WASD + setas). Função privada para evitar duplicação.
fn read_key_state() -> KeyState {
    let up = is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up);
    let down = is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down);
    let left = is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left);
    let right = is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right);

    KeyState { up, down, left, right }
}

/// Lê o estado atual das teclas e retorna a direção do jogador.
pub fn read_movement_input() -> Option<Direction> {
    let state = read_key_state();

    match (state.up, state.down, state.left, state.right) {
        (true, false, false, false) => Some(Direction::North),
        (false, true, false, false) => Some(Direction::South),
        (false, false, true, false) => Some(Direction::West),
        (false, false, false, true) => Some(Direction::East),
        _ => None, // Múltiplas teclas pressionadas ou nenhuma = sem direção válida
    }
}
