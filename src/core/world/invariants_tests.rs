use crate::core::event::GameEvent;
use crate::core::world::WorldState;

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
