use crate::core::{command::Command, event::GameEvent, grid::collision::Player};
use super::rng::SeededRng;
use crate::core::grid::tile_grid as tile_grid;

/// Carrega definições de tiles a partir de assets/data/tiles.json e cria um TileGrid.
fn load_tiles_from_json() -> std::result::Result<Vec<crate::data::tiles::TileDef>, String> {
    use serde::Deserialize;
    
    #[derive(Deserialize)]
    struct TilesJsonWrapper {
        tiles: std::collections::HashMap<String, crate::data::tiles::TileDef>,
    }

    let raw = std::fs::read_to_string("assets/data/tiles.json")
        .map_err(|e| format!("Failed to read assets/data/tiles.json: {}", e))?;

    let wrapper: TilesJsonWrapper = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to deserialize tiles.json: {}", e))?;

    Ok(wrapper.tiles.into_values().collect())
}
#[derive(Debug)]
pub struct WorldState {
    pub grid: tile_grid::TileGrid,
    pub player: Player,
    pub rng: SeededRng,
    pub elapsed_time: f32,
}

impl Default for WorldState {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldState {
    /// Inicializa o mundo com player no tile central mais próximo possível (X=144, Y=80).
    pub fn new() -> Self {
        let world = tile_grid::TileGrid::default();

        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(144, 80, initial_direction);

        WorldState {
            grid: world,
            player,
            rng: SeededRng::default(),
            elapsed_time: 0.0,
        }
    }

    /// Cria novo estado com seed fixo para testes determinísticos.
    pub fn with_seed(seed: u64) -> Self {
        let world = tile_grid::TileGrid::default();

        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(144, 80, initial_direction);

        WorldState {
            grid: world,
            player,
            rng: SeededRng::from_seed(seed),
            elapsed_time: 0.0,
        }
    }

    pub fn with_map(raw_map_json: &str) -> Result<Self, String> {
        use crate::data::map;

        let map_data = map::parse_map(raw_map_json)?;

        // Load tile definitions from JSON (floor=0, wall=1, empty=null sprite_index)
        let _tile_defs = load_tiles_from_json().unwrap_or_default();

        let mut world = tile_grid::TileGrid::new(map_data.width, map_data.height);

        for (i, &tile_id_u8) in map_data.grid.iter().enumerate() {
            let x = i % map_data.width as usize;
            let y = i / map_data.width as usize;
            
            // Map tile ID to sprite_index from tiles.json
            let sprite_idx = match tile_id_u8 {
                0 => Some(0), // floor
                1 => Some(1), // wall  
                _ => None,    // unknown/empty
            };

            world.tiles[x + y * map_data.width as usize] = 
                tile_grid::Tile::with_sprite(tile_id_u8 as u32, sprite_idx);
        }
        let spawn_x_pixels = (map_data.spawn.x as i32) * crate::core::grid::coords::TILE_SIZE;
        let spawn_y_pixels = (map_data.spawn.y as i32) * crate::core::grid::coords::TILE_SIZE;

        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(spawn_x_pixels, spawn_y_pixels, initial_direction);

        Ok(WorldState {
            grid: world,
            player,
            rng: SeededRng::default(),
            elapsed_time: 0.0,
        })
    }
}

impl WorldState {
    /// Simula um tick da simulação em tempo real. Atualiza `elapsed_time`, processa comandos via try_move(), e emite eventos (`PlayerMoved` ou `MovementBlocked`).
    pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent> {
        self.elapsed_time += dt;

        let mut events = Vec::new();

        for &command in commands {
            match command {
                Command::MoveNorth => {
                    if !self.player.try_move(&self.grid, 0, -16) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },

                Command::MoveSouth => {
                    if !self.player.try_move(&self.grid, 0, 16) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },

                Command::MoveWest => {
                    if !self.player.try_move(&self.grid, -16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },

                Command::MoveEast => {
                    if !self.player.try_move(&self.grid, 16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved { x: self.player.x, y: self.player.y });
                    }
                },
            }
        }

        events
    }
}
