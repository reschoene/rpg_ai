use macroquad::prelude::*;
use rpg_ai::{render, state}; // Import GameState from crate root

fn window_conf() -> Conf {
    Conf {
        window_title: "RPG AI - Pixel Art Grid Movement".to_owned(),
        window_width: 960,
        window_height: 540,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Inicializa estado do jogo com mundo vazio e jogador no centro (80, 80)
    let mut state = state::GameState::default_new();

    loop {
        // Processa input de movimento por frame
        state.process_input();

        // Renderiza world grid e player usando draw_world(&state.world, &state.player)
        render::world::draw_world(state.world_ref(), state.player_ref());

        next_frame().await;
    }
}
