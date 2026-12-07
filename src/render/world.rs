use crate::core::grid::collision::{Direction, Player};
use crate::core::grid::world::{GridWorld, TILE_SIZE};
use macroquad::prelude::*;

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
        _ => None,
    }
}

pub fn draw_world(world: &GridWorld, player: &Player) {
    let cam = Camera2D { target: vec2(160.0, 90.0), zoom: vec2(2.0 / 320.0, 2.0 / 180.0), ..Default::default() };
    set_camera(&cam);
    clear_background(Color::from_rgba(24, 28, 36, 255));

    let size = TILE_SIZE as f32;
    for y in 0..=world.bounds.bottom_tile {
        for x in 0..=world.bounds.right_tile {
            let color = if world.is_solid_at(x, y) {
                Color::from_rgba(70, 75, 90, 255)
            } else {
                Color::from_rgba(210, 195, 165, 255)
            };
            draw_rectangle(x as f32 * size, y as f32 * size, size, size, color);
        }
    }

    draw_rectangle(
        player.x as f32,
        player.y as f32,
        size,
        size,
        Color::from_rgba(220, 60, 60, 255),
    );
    set_default_camera();
}
