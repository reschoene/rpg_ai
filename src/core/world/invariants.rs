use crate::core::grid::coords::{MAX_WORLD_HEIGHT, MAX_WORLD_WIDTH, TILE_SIZE};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WorldInvariant {
    PlayerInBounds,
    PortalInBounds,
    TimeNonNegative,
    FadeBlockingConsistent,
    PortalAntiLoopSafe,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InvariantViolation {
    pub kind: WorldInvariant,
    pub detail: String,
}

pub fn check_invariants(world: &crate::core::world::WorldState) -> Vec<InvariantViolation> {
    let mut violations = Vec::new();

    if !check_player_in_bounds(world) {
        violations.push(InvariantViolation {
            kind: WorldInvariant::PlayerInBounds,
            detail: format!(
                "Player at ({}, {}) is outside world bounds of {}x{}",
                world.player.x,
                world.player.y,
                MAX_WORLD_WIDTH,
                MAX_WORLD_HEIGHT,
            ),
        });
    }

    if !check_portals_in_bounds(world) {
        violations.push(InvariantViolation {
            kind: WorldInvariant::PortalInBounds,
            detail: format!(
                "Portal at ({}, {}) is outside world bounds of {}x{}",
                world.portals.portals[0].x,
                world.portals.portals[0].y,
                MAX_WORLD_WIDTH,
                MAX_WORLD_HEIGHT,
            ),
        });
    }

    if !check_time_non_negative(world) {
        violations.push(InvariantViolation {
            kind: WorldInvariant::TimeNonNegative,
            detail: format!(
                "elapsed_time is invalid: {}",
                world.elapsed_time
            ),
        });
    }

    if !check_fade_blocking_consistent(world) {
        violations.push(InvariantViolation {
            kind: WorldInvariant::FadeBlockingConsistent,
            detail: "Fade blocking state does not match active fade condition".to_owned(),
        });
    }

    if !check_portal_anti_loop_safe(world) {
        violations.push(InvariantViolation {
            kind: WorldInvariant::PortalAntiLoopSafe,
            detail: "Player can immediately re-trigger the same portal in the transition frame".to_owned(),
        });
    }

    violations
}

fn check_player_in_bounds(world: &crate::core::world::WorldState) -> bool {
    let half_tile = TILE_SIZE as f32;
    let left = world.player.x as f32 - half_tile;
    let right = world.player.x as f32 + half_tile;
    let top = world.player.y as f32 - half_tile;
    let bottom = world.player.y as f32 + half_tile;

    left >= 0.0 && right <= MAX_WORLD_WIDTH as f32 && top >= 0.0 && bottom <= MAX_WORLD_HEIGHT as f32
}

fn check_portals_in_bounds(world: &crate::core::world::WorldState) -> bool {
    world.portals.portals.iter().all(|portal| {
        portal.x >= 0
            && portal.y >= 0
            && portal.x * TILE_SIZE < MAX_WORLD_WIDTH
            && portal.y * TILE_SIZE < MAX_WORLD_HEIGHT
    })
}

fn check_time_non_negative(world: &crate::core::world::WorldState) -> bool {
    let elapsed = world.elapsed_time;
    elapsed >= 0.0 && !elapsed.is_nan() && !elapsed.is_infinite()
}

fn check_fade_blocking_consistent(world: &crate::core::world::WorldState) -> bool {
    !(world.portals.fade_state == crate::core::portal::FadeState::FadingIn
        && world.portals.can_trigger)
}

fn check_portal_anti_loop_safe(world: &crate::core::world::WorldState) -> bool {
    if !world.portals.can_trigger {
        return true;
    }
    // FadingOut com can_trigger=true é anti-loop: o player pode re-trigger o mesmo
    // portal enquanto a transição ainda está em andamento.
    if world.portals.fade_state == crate::core::portal::FadeState::FadingOut {
        return false;
    }
    // Idle com can_trigger=true é o comportamento normal (não é anti-loop).
    true
}
