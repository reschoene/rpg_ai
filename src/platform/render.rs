// src/platform/render.rs - Renderização do mundo (ÚNICA camada com macroquad além main.rs)

use crate::core::{grid::collision::Player, grid::world::{GridWorld, TILE_SIZE}};
use macroquad::prelude::*;

/// Desenha o mundo e o jogador usando &WorldState imutável.
pub fn draw_world(world: &GridWorld, player: &Player) {
    // Configura a câmera 2D para viewport fixo 320x180 pixels (sem from_display_rect que inverte Y conforme regras AGENTS.md)
    
    let cam = Camera2D { target: vec2(160.0, 90.0), zoom: vec2(TILE_SIZE as f32 / world.pixel_dimensions().0 as f32, TILE_SIZE as f32 / world.pixel_dimensions().1 as f32), ..Default::default() };
    set_camera(&cam);

    // Limpa o fundo com cor escura (cor de fundo do jogo)
    clear_background(Color::from_rgba(24, 28, 36, 255));

    let size = TILE_SIZE as f32;

    // Desenha todos os tiles no grid
    for y in 0..=world.bounds.bottom_tile {
        for x in 0..=world.bounds.right_tile {
            let color = if world.is_solid_at(x, y) {
                Color::from_rgba(70, 75, 90, 255) // Cor de parede (cinza escuro)
            } else {
                Color::from_rgba(210, 195, 165, 255) // Cor do chão (bege claro)
            };

            draw_rectangle(x as f32 * size, y as f32 * size, size + 1.0, size + 1.0, color);
        }
    }

    // Desenha o jogador como um quadrado vermelho (usando x e y diretos do Player)
    draw_rectangle(
        player.x as f32 - 16.0 / 2.0,
        player.y as f32 - 16.0 / 2.0,
        size + 1.0,
        size + 1.0,
        Color::from_rgba(220, 60, 60, 255), // Vermelho para o jogador
    );

    set_default_camera();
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
