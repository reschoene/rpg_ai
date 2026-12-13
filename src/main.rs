use macroquad::prelude::*;
use rpg_ai::{platform, core};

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
    let map_json = std::fs::read_to_string("assets/data/map.json")
        .expect("Failed to read assets/data/map.json");

    // Load sprites asynchronously before the game loop
    let sprites = platform::sprites::SpriteAtlas::load().await;

    match core::world::WorldState::with_map(&map_json) {
        Ok(mut world) => {
            loop {
                let commands = platform::input::poll_commands();

                world.tick(get_frame_time(), &commands);

                platform::render::draw(&world.grid, &world.player, &sprites);

                next_frame().await;
            }
        },
        Err(e) => {
            println!("Failed to load map: {}", e);
            std::process::exit(1);
        }
    }
}
