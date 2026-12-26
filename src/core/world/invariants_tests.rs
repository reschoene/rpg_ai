use crate::core::event::GameEvent;
use crate::core::portal::{FadeState, Portal, PortalSystem};
use crate::core::world::WorldState;

#[test]
fn test_invariants_player_out_of_bounds() {
    let mut world = WorldState::with_seed(0, vec![]);
    world.player.x = 1000;
    world.player.y = 1000;

    let violations = world.check_invariants();
    assert!(!violations.is_empty());
    assert_eq!(violations[0].kind, crate::core::world::invariants::WorldInvariant::PlayerInBounds);
}

#[test]
fn test_invariants_portal_out_of_bounds() {
    let mut world = WorldState::with_seed(0, vec![]);
    world.portals.portals = vec![Portal {
        x: 500,
        y: 500,
        target_map_id: 1,
        target_x: 5,
        target_y: 5,
    }];

    let violations = world.check_invariants();
    assert!(!violations.is_empty());
    assert_eq!(violations[0].kind, crate::core::world::invariants::WorldInvariant::PortalInBounds);
}

#[test]
fn test_invariants_time_negative() {
    let mut world = WorldState::with_seed(0, vec![]);
    world.elapsed_time = -1.0;

    let violations = world.check_invariants();
    assert!(!violations.is_empty());
    assert_eq!(violations[0].kind, crate::core::world::invariants::WorldInvariant::TimeNonNegative);
}

#[test]
fn test_invariants_fade_blocking_inconsistent() {
    let mut world = WorldState::with_seed(0, vec![]);
    world.portals.fade_state = FadeState::FadingIn;
    world.portals.can_trigger = true;

    let violations = world.check_invariants();
    assert!(!violations.is_empty());
    assert_eq!(violations[0].kind, crate::core::world::invariants::WorldInvariant::FadeBlockingConsistent);
}

#[test]
fn test_invariants_anti_loop_satisfied() {
    let mut world = WorldState::with_seed(0, vec![]);
    world.portals.can_trigger = true;
    world.portals.fade_state = FadeState::Idle;

    let violations = world.check_invariants();
    assert!(violations.is_empty(), "Anti-loop invariant is always satisfied in current implementation");
}

#[test]
fn test_invariants_no_violations() {
    let map_json = std::fs::read_to_string("assets/data/maps/map_0_village.json").unwrap();
    let world = WorldState::with_map(&map_json).unwrap();

    let violations = world.check_invariants();
    assert!(violations.is_empty(), "Expected no violations, got: {:?}", violations);
}

#[test]
fn test_portal_triggers_when_player_reaches_tile() {
    let map_json = std::fs::read_to_string("assets/data/maps/map_0_village.json").unwrap();
    let mut world = WorldState::with_map(&map_json).unwrap();

    world.player.x = 32;
    world.player.y = 96;

    let mut portal_triggered = false;
    for _ in 0..30 {
        let commands = vec![crate::core::command::Command::MoveEast];
        let events = world.tick(0.016, &commands);

        for event in &events {
            if let GameEvent::PortalTriggered { .. } = event {
                portal_triggered = true;
            }
        }

        if portal_triggered {
            break;
        }
    }

    assert!(portal_triggered, "Portal should trigger when player reaches the portal tile");
}
