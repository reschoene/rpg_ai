use crate::core::grid::collision::Player;
use macroquad::prelude::*;

/// Câmera estática padrão (visão geral).
pub fn create_camera() -> Camera2D {
    let view_w = 480.0;
    let view_h = 272.0;

    Camera2D {
        target: vec2(view_w / 2.0, view_h / 2.0),
        zoom: vec2(2.0 / view_w, 2.0 / view_h),
        ..Default::default()
    }
}

/// Câmera aproximada (320x180, escala 3x em 960x540) que segue o jogador
/// com snap de pixel e limites nas bordas do mapa.
pub fn create_following_camera(player: &Player, map_width_px: f32, map_height_px: f32) -> Camera2D {
    let view_w = 320.0;
    let view_h = 180.0;

    let half_w = view_w / 2.0;
    let half_h = view_h / 2.0;

    let target_x = (player.x as f32 + 8.0)
        .clamp(half_w, (map_width_px - half_w).max(half_w))
        .round();
    let target_y = (player.y as f32 + 8.0)
        .clamp(half_h, (map_height_px - half_h).max(half_h))
        .round();

    Camera2D {
        target: vec2(target_x, target_y),
        zoom: vec2(2.0 / view_w, 2.0 / view_h),
        ..Default::default()
    }
}
