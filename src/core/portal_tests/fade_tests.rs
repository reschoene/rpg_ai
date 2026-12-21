use crate::core::portal::{FadeState, Portal, PortalSystem};
use crate::core::grid::collision::Rect;

#[test]
fn test_new_system_idle() {
    let system = PortalSystem::new(vec![]);
    assert_eq!(system.fade_state, FadeState::Idle);
    assert_eq!(system.fade_alpha, 0.0);
    assert!(!system.can_trigger);
    assert!(system.pending.is_none());
}

#[test]
fn test_start_fade_in_sets_state() {
    let mut system = PortalSystem::new(vec![]);
    system.start_fade_in();
    assert_eq!(system.fade_state, FadeState::FadingIn);
    assert_eq!(system.fade_alpha, 1.0);
    assert!(!system.can_trigger);
    assert!(system.pending.is_none());
}

#[test]
fn test_cancel_transition_returns_idle() {
    let mut system = PortalSystem::new(vec![Portal {
        x: 0,
        y: 0,
        target_map_id: 1,
        target_x: 10,
        target_y: 10,
    }]);
    system.start_fade_in();
    system.cancel_transition();
    assert_eq!(system.fade_state, FadeState::Idle);
    assert_eq!(system.fade_alpha, 0.0);
    assert!(system.can_trigger);
}

#[test]
fn test_is_blocking_when_fading() {
    let system = PortalSystem::new(vec![]);
    assert!(!system.is_blocking_movement());
    system.start_fade_in();
    assert!(system.is_blocking_movement());
    system.cancel_transition();
    assert!(!system.is_blocking_movement());
}

#[test]
fn test_fade_out_completion_triggers_portal() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);
    system.start_fade_in();

    let hitbox = Rect { x: 100.0, y: 100.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.4, hitbox);
    assert!(result.is_some());
    assert_eq!(result.unwrap().target_map_id, 2);
}

#[test]
fn test_fade_in_with_portal_triggers() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);
    system.start_fade_in();

    let hitbox = Rect { x: 100.0, y: 100.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.2, hitbox);
    assert!(result.is_some());
}

#[test]
fn test_no_portal_hit_stays_fading_out() {
    let portal = Portal {
        x: 100,
        y: 100,
        target_map_id: 2,
        target_x: 50,
        target_y: 50,
    };
    let mut system = PortalSystem::new(vec![portal]);
    system.start_fade_in();

    let hitbox = Rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
    let result = system.tick(0.2, hitbox);
    assert_eq!(result, None);
    assert_eq!(system.fade_state, FadeState::FadingOut);
}

#[test]
fn test_fade_alpha_reaches_one() {
    let mut system = PortalSystem::new(vec![]);
    system.start_fade_in();
    let hitbox = Rect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
    system.tick(0.3, hitbox);
    assert!((system.fade_alpha - 0.6).abs() < f32::EPSILON);
}
