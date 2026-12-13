use macroquad::prelude::*;
use crate::core::grid::collision::{Direction, Player};

/// Estado local de animação para ciclar frames na camada platform.
#[derive(Debug, Clone)]
pub struct AnimState {
    /// Última posição do player (x, y) - usado para detectar movimento.
    pub last_pos: Option<(f32, f32)>,
    /// Timer acumulado em dt quando o player está se movendo.
    pub timer: f32,
}

impl Default for AnimState {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimState {
    /// Cria novo estado de animação.
    pub fn new() -> Self {
        Self {
            last_pos: None,
            timer: 0.0,
        }
    }

    /// Atualiza o estado baseado na nova posição do player e dt.
    /// Retorna a coluna de frame para renderizar (0-3).
    pub fn update(&mut self, new_pos: Option<(f32, f32)>, dt: f32) -> u8 {
        let (anim_col, reset_timer) = if let Some((last_x, last_y)) = self.last_pos {
            match new_pos {
                None => (0, true),
                Some(pos) => {
                    if pos.0 == last_x && pos.1 == last_y {
                        self.timer = 0.0;
                        (0, false)
                    } else {
                        self.timer += dt * 60.0;
                        let col = ((self.timer % 4.0) as u8).min(3);
                        (col, false)
                    }
                },
            }
        } else {
            match new_pos {
                None => (0, true),
                Some(pos) => {
                    self.last_pos = Some(pos);
                    let col = ((self.timer % 4.0) as u8).min(3);
                    (col, false)
                },
            }
        };

        if reset_timer {
            self.last_pos = None;
            self.timer = 0.0;
        } else {
            let _ = new_pos.map(|p| self.last_pos = Some(p));
        }

        anim_col
    }
}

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

        if let Ok(player_texture) = load_texture("assets/sprites/player.png").await {
            if player_texture.width() == 96.0 && player_texture.height() == 96.0 {
                player_texture.set_filter(FilterMode::Nearest);
                atlas.player = Some(player_texture);
            } else {
                atlas.player = None;
            }
        }

        if let Ok(tileset_texture) = load_texture("assets/sprites/tileset.png").await {
            let w_valid = (tileset_texture.width() as u32).is_multiple_of(16) && 
                          (tileset_texture.height() as u32).is_multiple_of(16);

            if w_valid {
                tileset_texture.set_filter(FilterMode::Nearest);
                atlas.tileset = Some(tileset_texture);
            } else {
                atlas.tileset = None;
            }
        }

        atlas
    }
}

impl SpriteAtlas {
    /// Desenha o player com animação de caminhada e offset vertical correto.
    pub fn draw_player(&self, player: &Player, mut anim_state: AnimState) {
        if let Some(ref texture) = self.player {
            let anim_col = anim_state.update(Some((player.x as f32, player.y as f32)), 0.016);

            let dir_row = match player.direction {
                Direction::North => 0,
                Direction::South => 1,
                Direction::West => 2,
                Direction::East => 3,
            };

            let cell_size = 24.0;
            let source_x = (anim_col as f32) * cell_size;
            let source_y = (dir_row as f32) * cell_size;

            draw_texture_ex(
                texture,
                player.x as f32 - 4.0,
                player.y as f32 - 8.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(cell_size, cell_size)),
                    source: Some(Rect::new(source_x, source_y, cell_size, cell_size)),
                    ..Default::default()
                },
            );
        } else {
            draw_rectangle(
                player.x as f32 - 8.0,
                player.y as f32 - 8.0,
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
                let cols = (texture.width() / 16.0) as u32;
                
                let source_x = (idx % cols as usize) as f32 * tile_size;
                let source_y = (idx / cols as usize) as f32 * tile_size;

                draw_texture_ex(
                    texture,
                    dest_x - tile_size / 2.0,
                    dest_y - tile_size / 2.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(tile_size, tile_size)),
                        source: Some(Rect::new(source_x, source_y, tile_size, tile_size)),
                        ..Default::default()
                    },
                );
            } else {
                draw_rectangle(
                    dest_x - tile_size / 2.0,
                    dest_y - tile_size / 2.0,
                    tile_size,
                    tile_size,
                    fallback_color,
                );
            }
        } else {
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
