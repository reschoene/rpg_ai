use macroquad::prelude::*;

/// Cria a configuração fixa para viewport virtual 320x180 com tiles 16px.
pub fn create_camera() -> Camera2D {
    Camera2D {
        target: vec2(160.0, 88.0),
        zoom: vec2(2.0 / 320.0, 2.0 / 176.0),
        ..Default::default()
    }
}

/// Converte coordenadas de pixel na tela para tile no grid.
pub fn screen_to_tile(screen_x: f32, screen_y: f32) -> Option<(u32, u32)> {
    let cam = create_camera();

    let world_x = (screen_x - cam.target.x) / cam.zoom.x;
    let world_y = (screen_y - cam.target.y) / cam.zoom.y;

    Some((world_x.round() as u32, world_y.round() as u32))
}

