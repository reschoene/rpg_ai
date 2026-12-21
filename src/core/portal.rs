/// Sistema de portais com máquina de estados de fade e anti-loop espacial.
use super::grid::collision::Rect;

pub const FADE_DURATION: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portal {
    pub x: i32,
    pub y: i32,
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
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
}

impl PortalSystem {
    pub fn new(portals: Vec<Portal>) -> Self {
        Self {
            portals,
            can_trigger: false,
            fade_state: FadeState::Idle,
            fade_alpha: 0.0,
            pending: None,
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
    }

    pub fn is_blocking_movement(&self) -> bool {
        self.fade_state != FadeState::Idle
    }

    pub fn tick(&mut self, dt: f32, player_hitbox: Rect) -> Option<PendingPortal> {
        match self.fade_state {
            FadeState::FadingOut => {
                let mut still_in = false;
                for portal in &self.portals {
                    if player_hitbox.intersects(&Rect {
                        x: portal.x as f32,
                        y: portal.y as f32,
                        w: 1.0,
                        h: 1.0,
                    }) {
                        still_in = true;
                        break;
                    }
                }
                if still_in {
                    self.fade_alpha = (self.fade_alpha + dt / FADE_DURATION).min(1.0);
                    if self.fade_alpha >= 1.0 {
                        return self.pending.take();
                    }
                    return None;
                }
                self.fade_state = FadeState::FadingIn;
                self.fade_alpha = 1.0;
                self.can_trigger = true;
                self.pending = None;
                let mut triggered = false;
                for portal in &self.portals {
                    if player_hitbox.intersects(&Rect {
                        x: portal.x as f32,
                        y: portal.y as f32,
                        w: 1.0,
                        h: 1.0,
                    }) {
                        triggered = true;
                        break;
                    }
                }
                if triggered {
                    self.fade_state = FadeState::FadingOut;
                    self.fade_alpha = (dt / FADE_DURATION).min(1.0);
                } else {
                    self.fade_alpha = (self.fade_alpha - dt / FADE_DURATION).max(0.0);
                    if self.fade_alpha <= 0.0 {
                        self.fade_state = FadeState::Idle;
                        self.fade_alpha = 0.0;
                        return None;
                    }
                }
                None
            }
            FadeState::FadingIn => {
                let mut triggered = false;
                for portal in &self.portals {
                    if player_hitbox.intersects(&Rect {
                        x: portal.x as f32,
                        y: portal.y as f32,
                        w: 1.0,
                        h: 1.0,
                    }) {
                        triggered = true;
                        break;
                    }
                }
                if triggered {
                    self.fade_state = FadeState::FadingOut;
                    self.fade_alpha = (dt / FADE_DURATION).min(1.0);
                    self.pending = Some(PendingPortal {
                        target_map_id: self.portals[0].target_map_id,
                        target_x: self.portals[0].target_x,
                        target_y: self.portals[0].target_y,
                    });
                } else {
                    self.fade_alpha = (self.fade_alpha - dt / FADE_DURATION).max(0.0);
                    if self.fade_alpha <= 0.0 {
                        self.fade_state = FadeState::Idle;
                        self.fade_alpha = 0.0;
                        if let Some(p) = self.pending.take() {
                            return Some(p);
                        }
                        return None;
                    }
                }
                None
            }
            FadeState::Idle => {
                let mut triggered = false;
                for portal in &self.portals {
                    if player_hitbox.intersects(&Rect {
                        x: portal.x as f32,
                        y: portal.y as f32,
                        w: 1.0,
                        h: 1.0,
                    }) {
                        triggered = true;
                        break;
                    }
                }
                if triggered {
                    self.fade_state = FadeState::FadingOut;
                    self.fade_alpha = 0.0;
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
