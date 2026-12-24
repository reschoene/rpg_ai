use crate::core::portal::Portal;
use crate::core::world::{invariants::{check_invariants, WorldInvariant}, WorldState};

fn make_world(portals: Vec<Portal>) -> WorldState {
    let mut world = WorldState::new(portals);
    world.elapsed_time = 0.0;
    world
}

#[test]
fn player_in_bounds_within_world() {
    let world = make_world(Vec::new());
    let violations = check_invariants(&world);
    assert!(
        violations.is_empty(),
        "Player at (144, 80) should be in bounds, got: {:?}",
        violations
    );
}

#[test]
fn player_in_bounds_outside_world_left() {
    let mut world = make_world(Vec::new());
    world.player.x = -32;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PlayerInBounds);
}

#[test]
fn player_in_bounds_outside_world_right() {
    let mut world = make_world(Vec::new());
    world.player.x = 480 + 32;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PlayerInBounds);
}

#[test]
fn player_in_bounds_outside_world_top() {
    let mut world = make_world(Vec::new());
    world.player.y = -32;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PlayerInBounds);
}

#[test]
fn player_in_bounds_outside_world_bottom() {
    let mut world = make_world(Vec::new());
    world.player.y = 256 + 32;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PlayerInBounds);
}

#[test]
fn portal_in_bounds_valid() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let world = make_world(vec![portal]);
    let violations = check_invariants(&world);
    assert!(
        violations.is_empty(),
        "Valid portal should not violate invariants, got: {:?}",
        violations
    );
}

#[test]
fn portal_in_bounds_outside_left() {
    let portal = Portal {
        x: -1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let world = make_world(vec![portal]);
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PortalInBounds);
}

#[test]
fn portal_in_bounds_outside_right() {
    let portal = Portal {
        x: 30,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let world = make_world(vec![portal]);
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PortalInBounds);
}

#[test]
fn portal_in_bounds_outside_top() {
    let portal = Portal {
        x: 1,
        y: -1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let world = make_world(vec![portal]);
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PortalInBounds);
}

#[test]
fn portal_in_bounds_outside_bottom() {
    let portal = Portal {
        x: 1,
        y: 16,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let world = make_world(vec![portal]);
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::PortalInBounds);
}

#[test]
fn time_non_negative_valid() {
    let mut world = make_world(Vec::new());
    world.elapsed_time = 1.234;
    let violations = check_invariants(&world);
    assert!(
        violations.is_empty(),
        "Valid elapsed_time should not violate invariants, got: {:?}",
        violations
    );
}

#[test]
fn time_non_negative_negative() {
    let mut world = make_world(Vec::new());
    world.elapsed_time = -1.0;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::TimeNonNegative);
}

#[test]
fn time_non_negative_nan() {
    let mut world = make_world(Vec::new());
    world.elapsed_time = f32::NAN;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::TimeNonNegative);
}

#[test]
fn time_non_negative_infinite() {
    let mut world = make_world(Vec::new());
    world.elapsed_time = f32::INFINITY;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::TimeNonNegative);
}

#[test]
fn fade_blocking_consistent_idle() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let mut world = make_world(vec![portal]);
    world.portals.fade_state = crate::core::portal::FadeState::Idle;
    world.portals.fade_alpha = 0.0;
    world.portals.can_trigger = true;
    let violations = check_invariants(&world);
    assert!(
        violations.is_empty(),
        "Idle state should be consistent, got: {:?}",
        violations
    );
}

#[test]
fn fade_blocking_consistent_fading_in() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let mut world = make_world(vec![portal]);
    world.portals.fade_state = crate::core::portal::FadeState::FadingIn;
    world.portals.fade_alpha = 0.5;
    world.portals.can_trigger = false;
    let violations = check_invariants(&world);
    assert!(
        violations.is_empty(),
        "FadingIn state should be consistent, got: {:?}",
        violations
    );
}

#[test]
fn fade_blocking_consistent_inconsistent() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let mut world = make_world(vec![portal]);
    world.portals.fade_state = crate::core::portal::FadeState::FadingIn;
    world.portals.fade_alpha = 0.5;
    world.portals.can_trigger = true;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].kind, WorldInvariant::FadeBlockingConsistent);
}

#[test]
fn portal_anti_loop_safe_can_trigger_false() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let mut world = make_world(vec![portal]);
    world.portals.can_trigger = false;
    let violations = check_invariants(&world);
    assert!(
        violations.is_empty(),
        "can_trigger=false should be safe, got: {:?}",
        violations
    );
}

#[test]
fn portal_anti_loop_safe_fading_out() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let mut world = make_world(vec![portal]);
    world.portals.can_trigger = true;
    world.portals.fade_state = crate::core::portal::FadeState::FadingOut;
    world.portals.fade_alpha = 0.5;
    let violations = check_invariants(&world);
    assert!(violations.is_empty(), "FadingOut should not trigger PortalAntiLoopSafe");
}

#[test]
fn portal_anti_loop_safe_idle() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let mut world = make_world(vec![portal]);
    world.portals.can_trigger = true;
    world.portals.fade_state = crate::core::portal::FadeState::Idle;
    let violations = check_invariants(&world);
    assert!(
        violations.is_empty(),
        "Idle with can_trigger=true should be safe, got: {:?}",
        violations
    );
}

#[test]
fn portal_anti_loop_safe_can_trigger_false_fading_out() {
    let portal = Portal {
        x: 1,
        y: 1,
        target_map_id: 0,
        target_x: 1,
        target_y: 1,
    };
    let mut world = make_world(vec![portal]);
    world.portals.can_trigger = false;
    world.portals.fade_state = crate::core::portal::FadeState::FadingOut;
    let violations = check_invariants(&world);
    assert!(violations.is_empty(), "FadingOut with can_trigger=false should be safe");
}

#[test]
fn violation_detail_contains_position() {
    let mut world = make_world(Vec::new());
    world.player.x = -100;
    world.player.y = -50;
    let violations = check_invariants(&world);
    assert_eq!(violations.len(), 1);
    assert!(violations[0].detail.contains("-100"));
    assert!(violations[0].detail.contains("-50"));
}
