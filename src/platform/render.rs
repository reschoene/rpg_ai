// src/platform/render.rs - Renderização do mundo (ÚNICA camada com macroquad além main.rs)

use crate::core::{grid::collision::Player, grid::world::GridWorld};
use crate::platform::camera::create_camera;
use macroquad::prelude::*;

/// Desenha o mundo e o jogador usando &WorldState imutável.
pub fn draw_world(world: &GridWorld, player: &Player) {
    // Configura a câmera 2D para viewport fixo 320x180 pixels (sem from_display_rect que inverte Y conforme regras AGENTS.md)
    
    let cam = create_camera();

    set_camera(&cam);

    // Limpa o fundo com cor escura (cor de fundo do jogo) - na resolução da janela para texto nítido
    clear_background(Color::from_rgba(24, 28, 36, 255));

    let size = 16.0; // TILE_SIZE fixo (16px) para renderização alinhada ao grid
    
    // Desenha todos os tiles no grid usando iterator idiomático
    for y in 0..=world.bounds.bottom_tile {
        for x in 0..=world.bounds.right_tile {
            draw_tile_at(x, y, world, &cam, size);
        }
    }

    // Desenha o jogador como um quadrado vermelho (usando x e y diretos do Player - alinhados ao grid)
    draw_rectangle(
        player.x as f32,   // Posição exata no grid sem offset para centralizar
        player.y as f32,    // Posição exata no grid sem offset para centralizar
        size,                // Largura: TILE_SIZE = 16px (exatamente alinhado ao grid)
        size,                // Altura: igual à largura para quadrado perfeito de 16x16px
        Color::from_rgba(255, 0, 0, 255), // Vermelho brilhante para o jogador - DEBUG
    );

    set_default_camera(); // Volta para resolução da janela (960x540) para desenhar texto nítido
    
    // Debug: mostra posição do player em texto - sobreposto ao jogador, agora na alta resolução da tela
    draw_text(format!("Player at ({}, {})", player.x, player.y), 
              10.0, 20.0,   // Posição fixa no canto superior esquerdo para sempre visível
              20.0,         // Tamanho de fonte legível (aproximadamente 10px na janela)
              Color::from_rgba(255, 255, 255, 255)); // Branco para debug

}


/// Desenha um tile em (x, y) com a cor apropriada. Função privada para evitar repetição no loop principal.
fn draw_tile_at(
    x: u32, 
    y: u32, 
    world: &GridWorld, 
    _cam: &Camera2D, 
    size: f32
) {
    let color = if world.is_solid_at(x, y) {
        Color::from_rgba(70, 75, 90, 255) // Cor de parede (cinza escuro)
    } else {
        Color::from_rgba(210, 195, 165, 255) // Cor do chão (bege claro)
    };

    draw_rectangle(x as f32 * size, y as f32 * size, size, size, color);
}


/// Desenha um popup de texto flutuante (ex: dano recebido).
pub fn draw_damage_popup(text: &str) {
    let font_size = 14.0;
    
    if !text.is_empty() && text.len() < 50 { // Limite para evitar overflow
        let color = Color::from_rgba(255, 50, 50, 255);
        
        draw_text(text, -font_size / 2.0, -font_size * 1.5, font_size, color);
    }
}


/// Desenha barras de vida e UI do jogador (placeholder para expansão futura).
pub fn draw_ui(player: &Player) {
    // Placeholder para implementação futura da barra de vida
    
    let health_color = if player.x == 80 && player.y == 80 {
        Color::from_rgba(50, 200, 100, 255) // Verde quando saudável
    } else {
        Color::from_rgba(200, 50, 50, 255) // Vermelho quando ferido
    };

    draw_rectangle(-40.0, -60.0, 80.0, 10.0, health_color);
}

