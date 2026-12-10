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
    let mut world = core::world::WorldState::new();

    loop {
        let commands = platform::input::poll_commands();

        world.tick(get_frame_time(), &commands);

        platform::render::draw_world(&world.grid, &world.player);

        next_frame().await;
    }
}

