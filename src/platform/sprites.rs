use crate::core::grid::collision::{Direction, Player};
use macroquad::prelude::*;

const RENDER_SCALE: f32 = 2.0;

/// Estado local de animação para ciclar frames na camada platform.
#[derive(Debug, Clone)]
pub struct AnimState {
    pub last_pos: Option<(f32, f32)>,
    pub step_timer: f32,
    pub step_odd: bool,
    pub current_col: u8,
}

impl Default for AnimState {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimState {
    pub fn new() -> Self {
        Self {
            last_pos: None,
            step_timer: 0.0,
            step_odd: false,
            current_col: 0,
        }
    }

    pub fn update(&mut self, new_pos: Option<(f32, f32)>, dt: f32) -> u8 {
        let Some((x, y)) = new_pos else {
            self.last_pos = None;
            self.step_timer = 0.0;
            self.current_col = 0;
            return 0;
        };

        if let Some((last_x, last_y)) = self.last_pos {
            let moved = (x - last_x).abs() > f32::EPSILON || (y - last_y).abs() > f32::EPSILON;
            if moved {
                self.step_odd = !self.step_odd;
                self.step_timer = 0.11;
                self.current_col = if self.step_odd { 1 } else { 3 };
            } else if self.step_timer > 0.0 {
                self.step_timer = (self.step_timer - dt).max(0.0);
                self.current_col = if self.step_odd { 1 } else { 3 };
            } else {
                self.current_col = 0;
            }
        }

        self.last_pos = Some((x, y));
        self.current_col
    }
}

#[derive(Debug, Clone)]
pub struct SpriteAtlas {
    pub player: Option<Texture2D>,
    pub tileset: Option<Texture2D>,
    pub player_anim: AnimState,
}

impl Default for SpriteAtlas {
    fn default() -> Self {
        Self::new()
    }
}

impl SpriteAtlas {
    pub fn new() -> Self {
        Self {
            player: None,
            tileset: None,
            player_anim: AnimState::new(),
        }
    }

    pub async fn load() -> SpriteAtlas {
        let mut atlas = SpriteAtlas::default();

        // Suporta spritesheet 192x192 (48x48 por frame) e mantém fallback para 96x96
        if let Ok(player_texture) = load_texture("assets/sprites/player.png").await {
            let w = player_texture.width();
            let h = player_texture.height();
            if (w == 192.0 && h == 192.0) || (w == 96.0 && h == 96.0) {
                player_texture.set_filter(FilterMode::Nearest);
                atlas.player = Some(player_texture);
            }
        }

        // Suporta tileset 256x256 (32x32 por tile) e mantém fallback para 128x128
        if let Ok(tileset_texture) = load_texture("assets/sprites/tileset.png").await {
            let w_valid = (tileset_texture.width() as u32).is_multiple_of(16)
                && (tileset_texture.height() as u32).is_multiple_of(16);

            if w_valid {
                tileset_texture.set_filter(FilterMode::Nearest);
                atlas.tileset = Some(tileset_texture);
            }
        }

        atlas
    }

    pub fn draw_player(&mut self, player: &Player, dt: f32) {
        let anim_col = self
            .player_anim
            .update(Some((player.x as f32, player.y as f32)), dt);

        let dest_size = 48.0;
        let dest_x = player.x as f32 * RENDER_SCALE - 8.0;
        let dest_y = player.y as f32 * RENDER_SCALE - 22.0;


        if let Some(ref texture) = self.player {
            let dir_row = match player.direction {
                Direction::North => 0,
                Direction::South => 1,
                Direction::West => 2,
                Direction::East => 3,
            };

            let (effective_col, flip_x) = if player.direction == Direction::North {
                if anim_col == 0 {
                    (2, false)
                } else {
                    (3, self.player_anim.step_odd)
                }
            } else {
                (anim_col, false)
            };

            let cell_size = texture.width() / 4.0;
            let source_x = (effective_col as f32) * cell_size;
            let source_y = (dir_row as f32) * cell_size;

            draw_texture_ex(
                texture,
                dest_x,
                dest_y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(dest_size, dest_size)),
                    source: Some(Rect::new(source_x, source_y, cell_size, cell_size)),
                    flip_x,
                    ..Default::default()
                },
            );
        } else {
            draw_rectangle(
                player.x as f32 * RENDER_SCALE,
                player.y as f32 * RENDER_SCALE,
                32.0,
                32.0,
                Color::from_rgba(255, 80, 80, 255),
            );
        }
    }

    pub fn draw_tile(
        &self,
        sprite_index: Option<usize>,
        fallback_color: Color,
        logical_dest_x: f32,
        logical_dest_y: f32,
    ) {
        let dest_tile_size = 16.0 * RENDER_SCALE; // 32x32 na tela
        let dest_x = logical_dest_x * RENDER_SCALE;
        let dest_y = logical_dest_y * RENDER_SCALE;

        if let (Some(idx), Some(ref texture)) = (sprite_index, &self.tileset) {
            let cols = 8usize;
            let rows = 8usize;
            let src_tile_size = texture.width() / cols as f32;

            if src_tile_size > 0.0 && idx < cols * rows {
                let source_x = (idx % cols) as f32 * src_tile_size;
                let source_y = (idx / cols) as f32 * src_tile_size;

                draw_texture_ex(
                    texture,
                    dest_x,
                    dest_y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(dest_tile_size, dest_tile_size)),
                        source: Some(Rect::new(source_x, source_y, src_tile_size, src_tile_size)),
                        ..Default::default()
                    },
                );
                return;
            }
        }

        draw_rectangle(dest_x, dest_y, dest_tile_size, dest_tile_size, fallback_color);
    }

    pub fn is_loaded(&self) -> bool {
        self.player.is_some() && self.tileset.is_some()
    }
}
