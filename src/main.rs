use macroquad::prelude::*;
use rpg_ai::{platform, core}; // Import WorldState from crate root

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
    // Inicializa WorldState com mundo vazio e jogador no centro (80, 80)
    let mut world = core::world::WorldState::new();

    loop {
        // Processa input de movimento por frame via platform layer -> retorna Vec<Command>
        let commands = platform::input::poll_commands();

        // Simula um tick da simulação em tempo real (atualiza posição do jogador e gera eventos)
        world.tick(get_frame_time(), &commands);

        // Renderiza usando referências imutáveis (&WorldState.grid, &WorldState.player)
        platform::render::draw_world(&world.grid, &world.player);

        next_frame().await;
    }
}
