use macroquad::prelude::*;
use rpg_ai::{core, platform};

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
    let map_index_json = match std::fs::read_to_string("assets/data/maps.json") {
        Ok(json) => json,
        Err(e) => {
            println!("Failed to read assets/data/maps.json: {}", e);
            std::process::exit(1);
        }
    };
    let map_index: std::collections::HashMap<u8, String> =
        match rpg_ai::data::map::parse_map_index(&map_index_json) {
            Ok(index) => index,
            Err(e) => {
                println!("Failed to parse maps.json: {}", e);
                std::process::exit(1);
            }
        };
    let map_0_path = match map_index.get(&0) {
        Some(path) => path,
        None => {
            println!("Map 0 not found");
            std::process::exit(1);
        }
    };
    let map_0_json = match std::fs::read_to_string(map_0_path) {
        Ok(json) => json,
        Err(e) => {
            println!("Failed to read initial map: {}", e);
            std::process::exit(1);
        }
    };

    let mut sprites = platform::SpriteAtlas::load().await;

    let mut world = match core::world::WorldState::with_map(&map_0_json) {
        Ok(world) => world,
        Err(e) => {
            println!("Failed to load initial map: {}", e);
            std::process::exit(1);
        }
    };

    loop {
        let dt = get_frame_time();
        let commands = platform::input::poll_commands();
        let events = world.tick(dt, &commands);

        for event in events {
            if let core::event::GameEvent::PortalTriggered { target_map_id, target_x, target_y } = event {
                if let Some(path) = map_index.get(&target_map_id) {
                    let target_json = match std::fs::read_to_string(path) {
                        Ok(json) => json,
                        Err(e) => {
                            world.set_error_popup(format!("Failed to read target map: {}", e));
                            continue;
                        }
                    };
                    match rpg_ai::data::map::parse_map_with_portals(&target_json) {
                        Ok(map_data) => {
                            world.apply_map_transition(map_data, Some((target_x, target_y)));
                        }
                        Err(e) => {
                            world.set_error_popup(e);
                        }
                    }
                } else {
                    world.set_error_popup(format!("Map {} not found", target_map_id));
                }
            }
        }

        platform::render::draw(
            &world.grid,
            &world.player,
            &mut sprites,
            &world.portals,
            world.get_error_popup(),
        );

        next_frame().await;
    }
}
