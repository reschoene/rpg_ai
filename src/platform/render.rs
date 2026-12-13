use crate::core::{grid::collision::Player, grid::tile_grid::TileGrid};
use crate::platform::camera::create_camera;
use crate::platform::sprites::{SpriteAtlas, AnimState};
use macroquad::prelude::*;

pub fn draw_world(world: &TileGrid, player: &Player, sprites: &SpriteAtlas) {
    let cam = create_camera();

    set_camera(&cam);

    clear_background(Color::from_rgba(24, 28, 36, 255));

    for y in 0..world.height_tiles {
        for x in 0..world.width_tiles {
            draw_tile_at(x as u32, y as u32, world, &cam, sprites);
        }
    }

    let mut anim_state = AnimState::new();
    
    if sprites.player.is_some() {
        anim_state.update(Some((player.x as f32, player.y as f32)), 0.016);
    }

    sprites.draw_player(player, anim_state);

    set_default_camera();
}


fn draw_tile_at(
    x: u32, 
    y: u32, 
    world: &TileGrid, 
    _cam: &Camera2D,
    sprites: &SpriteAtlas,
) {
    let tile = match world.get_tile(x, y) {
        Some(t) => t,
        None => return,
    };

    let (sprite_index, fallback_color) = if tile.is_wall {
        (tile.sprite_index.map(|i| i as usize), Color::from_rgba(70, 75, 90, 255))
    } else {
        (tile.sprite_index.map(|i| i as usize), Color::from_rgba(210, 195, 165, 255))
    };

    sprites.draw_tile(sprite_index, fallback_color, 
        x as f32 * crate::core::grid::coords::TILE_SIZE as f32, 
        y as f32 * crate::core::grid::coords::TILE_SIZE as f32);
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

    draw_rectangle(-40.0, -60.0, 80.0, 10.0, health_color);
}


pub fn draw(world: &TileGrid, player: &Player, sprites: &SpriteAtlas) {
    draw_world(world, player, sprites);
    draw_ui(player);
}
