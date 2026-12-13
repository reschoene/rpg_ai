use macroquad::prelude::*;

const VIEWPORT_WIDTH: f32 = 480.0;
const VIEWPORT_HEIGHT: f32 = 270.0;
const TILE_SIZE: f32 = 16.0;

/// Cria a câmera ortogonal fixa para o viewport virtual 480x270.
pub fn create_camera() -> Camera2D {
    Camera2D {
        target: vec2(VIEWPORT_WIDTH / 2.0, VIEWPORT_HEIGHT / 2.0),
        zoom: vec2(2.0 / VIEWPORT_WIDTH, 2.0 / VIEWPORT_HEIGHT),
        ..Default::default()
    }
}

/// Converte coordenadas de pixel na tela para coordenadas de tile no grid.
pub fn screen_to_tile(screen_x: f32, screen_y: f32) -> Option<(u32, u32)> {
    let world = create_camera().screen_to_world(vec2(screen_x, screen_y));
    if world.x < 0.0 || world.y < 0.0 {
        return None;
    }
    Some((
        (world.x / TILE_SIZE).floor() as u32,
        (world.y / TILE_SIZE).floor() as u32,
    ))
}
