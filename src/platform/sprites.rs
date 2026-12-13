use macroquad::prelude::*;
use crate::core::grid::collision::{Direction, Player};

#[derive(Debug, Clone)]
pub struct SpriteAtlas {
    pub player: Option<Texture2D>,
    pub tileset: Option<Texture2D>,
}

impl Default for SpriteAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl SpriteAtlas {
    /// Cria novo atlas com texturas None (fallback para cores).
    pub fn new() -> Self {
        Self {
            player: None,
            tileset: None,
        }
    }

    pub async fn load() -> SpriteAtlas {
        let mut atlas = SpriteAtlas::default();

        // Load player texture with validation
        if let Ok(player_texture) = load_texture("assets/sprites/player.png").await {
            if player_texture.width() == 64.0 && player_texture.height() == 16.0 {
                player_texture.set_filter(FilterMode::Nearest);
                atlas.player = Some(player_texture);
            } else {
                // Fallback to None when dimensions are invalid - no log crate available
                atlas.player = None;
            }
        }

        // Load tileset texture with validation
        if let Ok(tileset_texture) = load_texture("assets/sprites/tileset.png").await {
            if tileset_texture.width() == 32.0 && tileset_texture.height() == 16.0 {
                tileset_texture.set_filter(FilterMode::Nearest);
                atlas.tileset = Some(tileset_texture);
            } else {
                // Fallback to None when dimensions are invalid - no log crate available
                atlas.tileset = None;
            }
        }

        atlas
    }
}

impl SpriteAtlas {
    pub fn draw_player(&self, player: &Player) {
        let (tx, ty) = (player.x as f32, player.y as f32);
        
        if let Some(ref texture) = self.player {
            // Map direction to frame index 0-3
            let frame_index = match player.direction {
                Direction::North => 0,
                Direction::South => 1,
                Direction::West => 2,
                Direction::East => 3,
            };

            let tile_size = 16.0;
            let source_x = (frame_index as f32) * tile_size;
            
            draw_texture_ex(
                texture,
                tx - tile_size / 2.0,
                ty - tile_size / 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(tile_size, tile_size)),
                    source: Some(Rect::new(source_x, 0.0, tile_size, tile_size)),
                    ..Default::default()
                },
            );
        } else {
            // Fallback to red rectangle when texture not loaded
            draw_rectangle(
                tx - 8.0,
                ty - 8.0,
                16.0,
                16.0,
                Color::from_rgba(255, 80, 80, 255),
            );
        }
    }

    pub fn draw_tile(&self, sprite_index: Option<usize>, fallback_color: Color, dest_x: f32, dest_y: f32) {
        let tile_size = 16.0;

        if let Some(idx) = sprite_index {
            if let Some(ref texture) = self.tileset {
                // Tileset has 2 tiles side by side (floor=0, wall=1)
                let source_x = (idx as f32 % 2.0) * tile_size;

                draw_texture_ex(
                    texture,
                    dest_x - tile_size / 2.0,
                    dest_y - tile_size / 2.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(tile_size, tile_size)),
                        source: Some(Rect::new(source_x, 0.0, tile_size, tile_size)),
                        ..Default::default()
                    },
                );
            } else {
                // Fallback to color when texture not loaded
                draw_rectangle(
                    dest_x - tile_size / 2.0,
                    dest_y - tile_size / 2.0,
                    tile_size,
                    tile_size,
                    fallback_color,
                );
            }
        } else {
            // sprite_index is null - use fallback color
            draw_rectangle(
                dest_x - tile_size / 2.0,
                dest_y - tile_size / 2.0,
                tile_size,
                tile_size,
                fallback_color,
            );
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.player.is_some() && self.tileset.is_some()
    }
}
