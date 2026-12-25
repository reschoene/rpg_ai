pub mod tick_logic;
pub mod world_build;
pub mod invariants;

#[cfg(test)]
#[path = "world/invariants_tests.rs"]
mod invariants_tests;

use super::rng::SeededRng;
use crate::core::command::Command;
use crate::core::event::GameEvent;
use crate::core::grid::collision::{Player, Rect};
use crate::core::grid::coords::TILE_SIZE;
use crate::core::portal::{Portal, PortalSystem};
use crate::data::tiles::TileDef;

#[derive(Debug)]
pub struct WorldState {
    pub grid: crate::core::grid::tile_grid::TileGrid,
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
        world_build::new(portals)
    }

    /// Cria novo estado com seed fixo para testes determinísticos.
    pub fn with_seed(seed: u64, portals: Vec<Portal>) -> Self {
        world_build::with_seed(seed, portals)
    }

    pub fn with_map(raw_map_json: &str) -> Result<Self, String> {
        world_build::with_map(raw_map_json)
    }

    pub fn apply_map_transition(
        &mut self,
        data: crate::data::map::MapDataWithPortals,
        portal_target: Option<(i32, i32)>,
    ) {
        world_build::apply_map_transition(self, data, portal_target)
    }

    pub fn set_error_popup(&mut self, msg: String) {
        world_build::set_error_popup(self, msg)
    }

    pub fn get_error_popup(&self) -> Option<&str> {
        world_build::get_error_popup(self)
    }

    pub fn is_error_popup_active(&self) -> bool {
        world_build::is_error_popup_active(self)
    }

    pub fn check_invariants(&self) -> Vec<invariants::InvariantViolation> {
        invariants::check_invariants(self)
    }

    pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent> {
        self.elapsed_time += dt;

        let movement_events = if self.portals.is_blocking_movement() {
            vec![GameEvent::MovementBlocked]
        } else {
            tick_logic::tick_player_movement(&mut self.player, &self.grid, commands)
        };

        let portal_hitbox = Rect {
            x: self.player.x as f32,
            y: self.player.y as f32,
            w: TILE_SIZE as f32,
            h: TILE_SIZE as f32,
        };

        let portal_event = tick_logic::tick_portal_system(&mut self.portals, portal_hitbox, dt);

        movement_events
            .into_iter()
            .chain(portal_event.into_iter().flat_map(|pending| {
                let event = GameEvent::PortalTriggered {
                    target_map_id: pending.target_map_id,
                    target_x: pending.target_x,
                    target_y: pending.target_y,
                };
                vec![event]
            }))
            .collect()
    }
}
