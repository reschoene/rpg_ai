// src/platform/camera.rs - Configuração da câmera 2D (ÚNICA camada com macroquad além main.rs)

use macroquad::prelude::*;

/// Cria a configuração fixa para viewport virtual 320x180 com tiles 16px.
pub fn create_camera() -> Camera2D {
    // Explicitamente NÃO usar from_display_rect (ele inverte o eixo Y).
    // Usamos zoom explícito: target no centro, cada pixel do mundo renderizado em tamanho natural na tela.
    
    let world_width = 320.0;   // Mundo tem exatamente 320px de largura (20 tiles × 16px)
    let world_height = 176.0;  // Mundo tem exatamente 176px de altura (11 tiles × 16px)
    
    Camera2D {
        target: vec2(world_width / 2.0, world_height / 2.0), // Centro do mundo (160, 88)
        zoom: vec2(3.5, 3.7),   // Zoom para que o mundo de 320x176 ocupe toda a janela de 960x540
                                // window_size/world_size ≈ 3.0-3.5 (cada pixel do mundo vira ~3-4 pixels na tela)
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
