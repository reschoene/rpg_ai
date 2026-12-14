use crate::core::{grid::collision::Player, grid::coords::TILE_SIZE, grid::tile_grid::TileGrid};
use crate::platform::camera::create_following_camera;
use crate::platform::sprites::SpriteAtlas;
use macroquad::prelude::*;

pub fn draw_world(world: &TileGrid, player: &Player, sprites: &mut SpriteAtlas) {
    let map_width_px = world.width_tiles as f32 * TILE_SIZE as f32;
    let map_height_px = world.height_tiles as f32 * TILE_SIZE as f32;

    let cam = create_following_camera(player, map_width_px, map_height_px);
    set_camera(&cam);

    clear_background(Color::from_rgba(24, 28, 36, 255));

    for y in 0..world.height_tiles {
        for x in 0..world.width_tiles {
            draw_tile_at(x as u32, y as u32, world, sprites);
        }
    }

    // Sombra de contato sob os pés do jogador
    draw_ellipse(
        player.x as f32 + 8.0,
        player.y as f32 + 14.0,
        6.0,
        2.5,
        0.0,
        Color::from_rgba(0, 0, 0, 90),
    );

    sprites.draw_player(player, get_frame_time());

    set_default_camera();
}

fn draw_tile_at(x: u32, y: u32, world: &TileGrid, sprites: &SpriteAtlas) {
    let tile = match world.get_tile(x, y) {
        Some(t) => t,
        None => return,
    };

    let fallback_color = if tile.is_wall {
        Color::from_rgba(70, 75, 90, 255)
    } else {
        Color::from_rgba(210, 195, 165, 255)
    };

    let dest_x = x as f32 * TILE_SIZE as f32;
    let dest_y = y as f32 * TILE_SIZE as f32;

    if tile.id == 5 || tile.id == 7 {
        sprites.draw_tile(Some(0), fallback_color, dest_x, dest_y);
    } else if tile.id == 8 {
        sprites.draw_tile(Some(24), fallback_color, dest_x, dest_y);
    }

    let sprite_index = tile.sprite_index.map(|i| i as usize);
    sprites.draw_tile(sprite_index, fallback_color, dest_x, dest_y);
}

pub fn draw_damage_popup(text: &str) {
    let font_size = 14.0;

    if !text.is_empty() && text.len() < 50 {
        let color = Color::from_rgba(255, 50, 50, 255);
        draw_text(text, -font_size / 2.0, -font_size * 1.5, font_size, color);
    }
}

pub fn draw_ui(player: &Player) {
    let health_color = if player.x == 80 && player.y == 80 {
        Color::from_rgba(50, 200, 100, 255)
    } else {
        Color::from_rgba(200, 50, 50, 255)
    };

    draw_rectangle(16.0, 16.0, 80.0, 10.0, health_color);
}

pub fn draw(world: &TileGrid, player: &Player, sprites: &mut SpriteAtlas) {
    draw_world(world, player, sprites);
    draw_ui(player);
}
