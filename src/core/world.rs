use super::rng::SeededRng;
use crate::core::grid::tile_grid;
use crate::core::{
    command::Command,
    event::GameEvent,
    grid::collision::{Player, Rect},
    grid::coords::TILE_SIZE,
    portal::{Portal, PortalSystem},
};
use crate::data::map::parse_map_with_portals;
use crate::data::tiles::{load_tile_defs, TileDef};

#[derive(Debug)]
pub struct WorldState {
    pub grid: tile_grid::TileGrid,
    pub player: Player,
    pub rng: SeededRng,
    pub elapsed_time: f32,
    pub portals: PortalSystem,
    pub tile_defs: Vec<TileDef>,
    pub error_popup: Option<String>,
    pub error_popup_timer: f32,
}

impl Default for WorldState {
    fn default() -> Self {
        Self::new(vec![])
    }
}

impl WorldState {
    /// Inicializa o mundo com player no tile central mais próximo possível (X=144, Y=80).
    pub fn new(portals: Vec<Portal>) -> Self {
        let world = tile_grid::TileGrid::default();

        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(144, 80, initial_direction);

        WorldState {
            grid: world,
            player,
            rng: SeededRng::default(),
            elapsed_time: 0.0,
            portals: PortalSystem::new(portals),
            tile_defs: Vec::new(),
            error_popup: None,
            error_popup_timer: 0.0,
        }
    }

    /// Cria novo estado com seed fixo para testes determinísticos.
    pub fn with_seed(seed: u64, portals: Vec<Portal>) -> Self {
        let world = tile_grid::TileGrid::default();

        let initial_direction = crate::core::grid::collision::Direction::South;
        let player = Player::new(144, 80, initial_direction);

        WorldState {
            grid: world,
            player,
            rng: SeededRng::from_seed(seed),
            elapsed_time: 0.0,
            portals: PortalSystem::new(portals),
            tile_defs: Vec::new(),
            error_popup: None,
            error_popup_timer: 0.0,
        }
    }

    pub fn with_map(raw_map_json: &str) -> Result<Self, String> {
        let map_data = parse_map_with_portals(raw_map_json)?;
        let tile_defs = load_tile_defs("assets/data/tiles.json").unwrap_or_default();
        Self::from_map_data(map_data, &tile_defs)
    }

    pub fn from_map_data(
        map_data: crate::data::map::MapDataWithPortals,
        tile_defs: &[TileDef],
    ) -> Result<Self, String> {
        let mut world = tile_grid::TileGrid::new(map_data.width, map_data.height);

        for (i, &tile_id_u8) in map_data.grid.iter().enumerate() {
            let x = i % map_data.width as usize;
            let y = i / map_data.width as usize;

            let tile = match tile_defs.get(tile_id_u8 as usize) {
                Some(def) => def.to_tile(tile_id_u8 as u32),
                None => tile_grid::Tile {
                    id: tile_id_u8 as u32,
                    is_wall: tile_id_u8 >= 2,
                    sprite_index: Some(tile_id_u8 * 8),
                },
            };

            world.tiles[x + y * map_data.width as usize] = tile;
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
            portals: PortalSystem::new(vec![]),
            tile_defs: tile_defs.to_vec(),
            error_popup: None,
            error_popup_timer: 0.0,
        })
    }

    pub fn apply_map_transition(
        &mut self,
        data: crate::data::map::MapDataWithPortals,
        _target_x: i32,
        _target_y: i32,
    ) -> Result<(), String> {
        let mut world = tile_grid::TileGrid::new(data.width, data.height);

        for (i, &tile_id_u8) in data.grid.iter().enumerate() {
            let x = i % data.width as usize;
            let y = i / data.width as usize;

            let tile = match self.tile_defs.get(tile_id_u8 as usize) {
                Some(def) => def.to_tile(tile_id_u8 as u32),
                None => tile_grid::Tile {
                    id: tile_id_u8 as u32,
                    is_wall: tile_id_u8 >= 2,
                    sprite_index: Some(tile_id_u8 * 8),
                },
            };

            world.tiles[x + y * data.width as usize] = tile;
        }

        let portals = data.portals;
        let portal_objs = portals.into_iter().map(|p| Portal {
            x: p.x,
            y: p.y,
            target_map_id: p.target_map_id,
            target_x: p.target_x,
            target_y: p.target_y,
        }).collect();

        self.grid = world;
        self.player = Player::new(
            (data.spawn.x as i32) * crate::core::grid::coords::TILE_SIZE,
            (data.spawn.y as i32) * crate::core::grid::coords::TILE_SIZE,
            crate::core::grid::collision::Direction::South,
        );
        self.portals = PortalSystem::new(portal_objs);
        self.portals.start_fade_in();
        Ok(())
    }

    pub fn set_error_popup(&mut self, msg: String) {
        self.portals.cancel_transition();
        self.error_popup = Some(msg);
        self.error_popup_timer = self.elapsed_time;
    }

    pub fn get_error_popup(&self) -> Option<&str> {
        let Some(msg) = &self.error_popup else {
            return None;
        };
        if self.elapsed_time - self.error_popup_timer < 3.0 {
            Some(msg)
        } else {
            None
        }
    }

    pub fn is_error_popup_active(&self) -> bool {
        if self.error_popup.is_some() {
            self.elapsed_time - self.error_popup_timer < 3.0
        } else {
            false
        }
    }

    pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent> {
        self.elapsed_time += dt;

        let mut events = Vec::new();

        for &command in commands {
            match command {
                Command::MoveNorth => {
                    if self.portals.is_blocking_movement() {
                        events.push(GameEvent::MovementBlocked);
                        continue;
                    }
                    if !self.player.try_move(&self.grid, 0, -16) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved {
                            x: self.player.x,
                            y: self.player.y,
                        });
                    }
                }
                Command::MoveSouth => {
                    if self.portals.is_blocking_movement() {
                        events.push(GameEvent::MovementBlocked);
                        continue;
                    }
                    if !self.player.try_move(&self.grid, 0, 16) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved {
                            x: self.player.x,
                            y: self.player.y,
                        });
                    }
                }
                Command::MoveWest => {
                    if self.portals.is_blocking_movement() {
                        events.push(GameEvent::MovementBlocked);
                        continue;
                    }
                    if !self.player.try_move(&self.grid, -16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved {
                            x: self.player.x,
                            y: self.player.y,
                        });
                    }
                }
                Command::MoveEast => {
                    if self.portals.is_blocking_movement() {
                        events.push(GameEvent::MovementBlocked);
                        continue;
                    }
                    if !self.player.try_move(&self.grid, 16, 0) {
                        events.push(GameEvent::MovementBlocked);
                    } else {
                        events.push(GameEvent::PlayerMoved {
                            x: self.player.x,
                            y: self.player.y,
                        });
                    }
                }
            }
        }

        self.portals.tick(dt, self.player_hitbox());
        if let Some(pending) = self.portals.pending.take() {
            events.push(GameEvent::PortalTriggered {
                target_map_id: pending.target_map_id,
                target_x: pending.target_x,
                target_y: pending.target_y,
            });
        }

        events
    }

    fn player_hitbox(&self) -> Rect {
        Rect {
            x: self.player.x as f32,
            y: self.player.y as f32,
            w: TILE_SIZE as f32,
            h: TILE_SIZE as f32,
        }
    }
}
