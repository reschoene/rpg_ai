/// Sistema de portais com máquina de estados de fade e anti-loop espacial.
use serde::{Deserialize, Serialize};
use super::grid::collision::Rect;
use super::grid::coords::TILE_SIZE;

pub const FADE_DURATION: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portal {
    pub x: i32,
    pub y: i32,
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FadeState {
    Idle,
    FadingOut,
    FadingIn,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingPortal {
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone)]
pub struct PortalSystem {
    pub portals: Vec<Portal>,
    pub can_trigger: bool,
    pub fade_state: FadeState,
    pub fade_alpha: f32,
    pub pending: Option<PendingPortal>,
    pub triggered_from_spawn: bool,
    pub just_teleported: bool,
}

impl PortalSystem {
    pub fn new(portals: Vec<Portal>) -> Self {
        Self {
            portals,
            can_trigger: false,
            fade_state: FadeState::Idle,
            fade_alpha: 0.0,
            pending: None,
            triggered_from_spawn: false,
            just_teleported: false,
        }
    }

    pub fn start_fade_in(&mut self) {
        self.can_trigger = false;
        self.fade_state = FadeState::FadingIn;
        self.fade_alpha = 1.0;
        self.pending = None;
    }

    pub fn cancel_transition(&mut self) {
        self.fade_state = FadeState::Idle;
        self.fade_alpha = 0.0;
        self.pending = None;
        self.can_trigger = true;
        self.triggered_from_spawn = false;
    }

    pub fn is_blocking_movement(&self) -> bool {
        self.fade_state == FadeState::FadingIn
    }

    pub fn tick(&mut self, dt: f32, player_hitbox: Rect) -> Option<PendingPortal> {
        // Resetar flag no início do tick se o player não está sobre o portal de destino
        let mut on_target = false;
        for portal in &self.portals {
            if player_hitbox.intersects(&Rect {
                x: (portal.x * TILE_SIZE) as f32,
                y: (portal.y * TILE_SIZE) as f32,
                w: TILE_SIZE as f32,
                h: TILE_SIZE as f32,
            }) {
                on_target = true;
                break;
            }
        }
        if self.just_teleported && !on_target {
            self.just_teleported = false;
        }

        match self.fade_state {
            FadeState::FadingOut => {
                let mut blocked = false;
                for portal in &self.portals {
                    if player_hitbox.intersects(&Rect {
                        x: (portal.x * TILE_SIZE) as f32,
                        y: (portal.y * TILE_SIZE) as f32,
                        w: TILE_SIZE as f32,
                        h: TILE_SIZE as f32,
                    }) {
                        blocked = true;
                        break;
                    }
                }
                if !blocked {
                    self.can_trigger = true;
                }
                if dt >= 0.016 {
                    self.fade_alpha = (self.fade_alpha + dt / FADE_DURATION).min(1.0);
                }
                if self.fade_alpha >= 1.0 {
                    return self.pending.take();
                }
                None
            }
            FadeState::FadingIn => {
                self.fade_alpha = (self.fade_alpha - dt / FADE_DURATION).max(0.0);
                if self.fade_alpha <= 0.0 {
                    self.fade_state = FadeState::FadingOut;
                    self.fade_alpha = 1.0;
                }
                None
            }
            FadeState::Idle => {
                let mut triggered = false;
                for portal in &self.portals {
                    if player_hitbox.intersects(&Rect {
                        x: (portal.x * TILE_SIZE) as f32,
                        y: (portal.y * TILE_SIZE) as f32,
                        w: TILE_SIZE as f32,
                        h: TILE_SIZE as f32,
                    }) {
                        if self.just_teleported {
                            // Não encadear teleportes; bloquear até o player sair do portal
                            self.can_trigger = true;
                        } else {
                            triggered = true;
                            break;
                        }
                    }
                }
                if triggered {
                    self.fade_state = FadeState::FadingIn;
                    self.fade_alpha = 1.0;
                    self.can_trigger = false;
                    self.pending = Some(PendingPortal {
                        target_map_id: self.portals[0].target_map_id,
                        target_x: self.portals[0].target_x,
                        target_y: self.portals[0].target_y,
                    });
                } else {
                    self.can_trigger = true;
                }
                None
            }
        }
    }
}
