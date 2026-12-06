mod core;
mod data;
mod render;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "RPG AI - Pixel Art".to_owned(),
        window_width: 960,
        window_height: 540,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(BLACK);
        next_frame().await;
    }
}
