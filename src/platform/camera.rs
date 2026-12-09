// src/platform/camera.rs - Configuração da câmera 2D (ÚNICA camada com macroquad além main.rs)

use crate::core::grid::world::TILE_SIZE;
use macroquad::prelude::*;

/// Cria a configuração fixa para viewport virtual 320x180 com tiles 16px.
pub fn create_camera() -> Camera2D {
    // Explicitamente NÃO usar from_display_rect (ele inverte o eixo Y).
    // Usamos zoom explícito: target no centro, zoom ajustado para cada dimensão separadamente.
    let viewport_width = 320.0;
    let viewport_height = 180.0;

    Camera2D {
        target: vec2(viewport_width / 2.0, viewport_height / 2.0), // Centro da tela (160, 90)
        zoom: vec2(
            TILE_SIZE as f32 / viewport_width, // Zoom X para mapear mundo à largura da tela
            TILE_SIZE as f32 / viewport_height, // Zoom Y para mapear mundo à altura da tela
        ),
        ..Default::default()
    }
}

/// Converte coordenadas de pixel na tela (0..=319, 0..=179) para tile no grid.
pub fn screen_to_tile(screen_x: f32, screen_y: f32) -> Option<(u32, u32)> {
    let cam = create_camera();

    // Transforma coordenadas de tela em mundo usando o zoom e target da câmera
    let world_x = (screen_x - cam.target.x) / cam.zoom.x;
    let world_y = (screen_y - cam.target.y) / cam.zoom.y;

    // Converte para tile coordinates arredondando ao inteiro mais próximo
    Some((world_x.round() as u32, world_y.round() as u32))
}
