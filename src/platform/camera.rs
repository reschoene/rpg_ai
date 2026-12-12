use macroquad::prelude::*;

/// Constantes de viewport virtual: 480x270 px (30 tiles × 16px largura = 480px, 16 tiles × 16px altura = 256px, margem vertical de 14px)
const VIEWPORT_WIDTH: f32 = 480.0;
const VIEWPORT_HEIGHT: f32 = 270.0;

/// Cria a configuração fixa para viewport virtual 480x270 com tiles 16px e margem vertical de 14px.
pub fn create_camera() -> Camera2D {
    let target_center_x = VIEWPORT_WIDTH / 2.0;
    let target_center_y = (VIEWPORT_HEIGHT + 14.0) / 2.0;

    Camera2D {
        target: vec2(target_center_x, target_center_y),
        zoom: vec2(2.0 / VIEWPORT_WIDTH, 2.0 / VIEWPORT_HEIGHT),
        ..Default::default()
    }
}

/// Converte coordenadas de pixel na tela para tile no grid usando as dimensões do viewport (480x270).
pub fn screen_to_tile(screen_x: f32, screen_y: f32) -> Option<(u32, u32)> {
    let cam = create_camera();
    
    let world_x = (screen_x - cam.target.x) / cam.zoom.x;
    let world_y = (screen_y - cam.target.y) / cam.zoom.y;

    Some((world_x.round() as u32, world_y.round() as u32))
}

