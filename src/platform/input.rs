// src/platform/input.rs - Leitura de input do teclado (ÚNICA camada com macroquad além main.rs)

use crate::core::{command::Command, grid::collision::Direction};
use macroquad::prelude::*;

/// Lê o estado atual das teclas e retorna um vetor de comandos.
pub fn poll_commands() -> Vec<Command> {
    // Leitura não-mutável do teclado via macroquad
    let up = is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up);
    let down = is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down);
    let left = is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left);
    let right = is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right);

    // Converte input para comandos de movimento (apenas um comando por frame, prioridade: último pressionado)
    if up {
        return vec![Command::MoveNorth];
    } else if down {
        return vec![Command::MoveSouth];
    } else if left {
        return vec![Command::MoveWest];
    } else if right {
        return vec![Command::MoveEast];
    }

    // Sem input válido, retorna vetor vazio (jogador não se move)
    Vec::new()
}

/// Lê o estado atual das teclas e retorna a direção do jogador.
pub fn read_movement_input() -> Option<Direction> {
    let up = is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up);
    let down = is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down);
    let left = is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left);
    let right = is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right);

    match (up, down, left, right) {
        (true, false, false, false) => Some(Direction::North),
        (false, true, false, false) => Some(Direction::South),
        (false, false, true, false) => Some(Direction::West),
        (false, false, false, true) => Some(Direction::East),
        _ => None, // Múltiplas teclas pressionadas ou nenhuma = sem direção válida
    }
}
