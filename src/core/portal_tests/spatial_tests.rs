use crate::core::portal::{FadeState, Portal, PortalSystem};
use crate::core::grid::collision::Rect;

#[test]
fn test_overlap_detection_at_portal_center() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);

    let hitbox = Rect { x: 99.0, y: 99.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.0, hitbox);
    assert_eq!(result, None);
    assert_eq!(system.fade_state, FadeState::FadingOut);
    assert!(!system.can_trigger);
}

#[test]
fn test_no_overlap_when_far_away() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);

    let hitbox = Rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.0, hitbox);
    assert_eq!(result, None);
    assert!(system.can_trigger);
}

#[test]
fn test_overlap_with_multiple_portals_triggers_first() {
    let portal1 = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let portal2 = Portal {
        x: 200,
        y: 200,
        target_map_id: 3,
        target_x: 75,
        target_y: 75,
    };
    let mut system = PortalSystem::new(vec![portal1, portal2]);

    let hitbox = Rect { x: 100.0, y: 100.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.0, hitbox);
    assert_eq!(result, None);
    assert_eq!(system.pending.as_ref().unwrap().target_map_id, 2);
}

#[test]
fn test_can_trigger_resets_after_transition() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);
    system.start_fade_in();
    assert!(!system.can_trigger);
    system.cancel_transition();
    assert!(system.can_trigger);
}

#[test]
fn test_no_portal_hit_after_fade_out_returns_none() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);
    system.start_fade_in();
    system.cancel_transition();

    let hitbox = Rect { x: 100.0, y: 100.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.3, hitbox);
    assert_eq!(result, None);
    assert_eq!(system.fade_state, FadeState::Idle);
}

#[test]
fn test_multiple_portals_no_overlap_no_trigger() {
    let portal1 = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let portal2 = Portal {
        x: 200,
        y: 200,
        target_map_id: 3,
        target_x: 75,
        target_y: 75,
    };
    let mut system = PortalSystem::new(vec![portal1, portal2]);

    let hitbox = Rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.0, hitbox);
    assert_eq!(result, None);
    assert!(system.can_trigger);
}

#[test]
fn test_portal_hitbox_exact_boundary_overlap() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);

    let hitbox = Rect { x: 100.0, y: 100.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.0, hitbox);
    assert_eq!(result, None);
    assert_eq!(system.fade_state, FadeState::FadingOut);
}
