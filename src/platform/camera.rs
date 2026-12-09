// src/platform/camera.rs - Configuração da câmera 2D (ÚNICA camada com macroquad além main.rs)

use macroquad::prelude::*;

/// Cria a configuração fixa para viewport virtual 320x180 com tiles 16px.
pub fn create_camera() -> Camera2D {
    // Explicitamente NÃO usar from_display_rect (ele inverte o eixo Y).
    // Usamos zoom explícito em NDC: target no centro, cada pixel do mundo renderizado com escala correta na tela.
    
    Camera2D {
        target: vec2(160.0, 88.0), // Centro exato de mundo 320x176 pixels
        zoom: vec2(2.0 / 320.0, 2.0 / 176.0),   // NDC formula correta para enquadrar mundo inteiro na tela (Y positivo)
                                                // Cada pixel do mundo vira ~6-8 pixels na tela (tamanho visual correto)
        ..Default::default()
    }
}

/// Converte coordenadas de pixel na tela para tile no grid.
pub fn screen_to_tile(screen_x: f32, screen_y: f32) -> Option<(u32, u32)> {
    let cam = create_camera();

    // Transforma coordenadas de tela em mundo usando o zoom e target da câmera
    let world_x = (screen_x - cam.target.x) / cam.zoom.x;
    let world_y = (screen_y - cam.target.y) / cam.zoom.y;

    // Converte para tile coordinates arredondando ao inteiro mais próximo
    Some((world_x.round() as u32, world_y.round() as u32))
}
