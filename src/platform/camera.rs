use crate::core::grid::collision::Player;
use macroquad::prelude::*;

const RENDER_SCALE: f32 = 2.0;

/// Câmera estática padrão (visão geral em escala 32x32).
pub fn create_camera() -> Camera2D {
    let view_w = 480.0 * RENDER_SCALE;
    let view_h = 272.0 * RENDER_SCALE;

    Camera2D {
        target: vec2(view_w / 2.0, view_h / 2.0),
        zoom: vec2(2.0 / view_w, 2.0 / view_h),
        ..Default::default()
    }
}

/// Câmera aproximada (640x360, equivalente ao zoom da Opção 1 em tiles 32x32)
/// que segue o jogador com snap de pixel e limites nas bordas do mapa.
pub fn create_following_camera(player: &Player, map_width_px: f32, map_height_px: f32) -> Camera2D {
    let view_w = 640.0;
    let view_h = 360.0;

    let half_w = view_w / 2.0;
    let half_h = view_h / 2.0;

    let scaled_map_w = map_width_px * RENDER_SCALE;
    let scaled_map_h = map_height_px * RENDER_SCALE;

    let target_x = (player.x as f32 * RENDER_SCALE + 16.0)
        .clamp(half_w, (scaled_map_w - half_w).max(half_w))
        .round();
    let target_y = (player.y as f32 * RENDER_SCALE + 16.0)
        .clamp(half_h, (scaled_map_h - half_h).max(half_h))
        .round();

    Camera2D {
        target: vec2(target_x, target_y),
        zoom: vec2(2.0 / view_w, 2.0 / view_h),
        ..Default::default()
    }
}
