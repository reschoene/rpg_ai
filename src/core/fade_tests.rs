#[cfg(test)]
mod tests {
    use crate::core::grid::collision::Rect;
    use crate::core::portal::{FadeState, Portal, PortalSystem};

    #[test]
    fn test_portal_system_new() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let system = PortalSystem::new(portals);
        assert_eq!(system.fade_state, FadeState::Idle);
        assert_eq!(system.fade_alpha, 0.0);
        assert!(!system.can_trigger);
        assert!(system.pending.is_none());
    }

    #[test]
    fn test_portal_system_start_fade_in() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        system.start_fade_in();
        assert_eq!(system.fade_state, FadeState::FadingIn);
        assert_eq!(system.fade_alpha, 1.0);
        assert!(!system.can_trigger);
        assert!(system.pending.is_none());
    }

    #[test]
    fn test_portal_system_cancel_transition() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        system.start_fade_in();
        system.cancel_transition();
        assert_eq!(system.fade_state, FadeState::Idle);
        assert_eq!(system.fade_alpha, 0.0);
        assert!(system.can_trigger);
        assert!(system.pending.is_none());
    }

    #[test]
    fn test_portal_system_is_blocking_movement() {
        let portals_a = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let portals_b = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let system = PortalSystem::new(portals_a);
        assert!(!system.is_blocking_movement());
        let mut system2 = PortalSystem::new(portals_b);
        system2.start_fade_in();
        assert!(system2.is_blocking_movement());
    }

    #[test]
    fn test_portal_system_tick_fade_out() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        system.start_fade_in();
        let hitbox = Rect {
            x: 160.0,
            y: 160.0,
            w: 16.0,
            h: 16.0,
        };
        let result = system.tick(0.1, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingIn);
        assert_eq!(system.fade_alpha, 0.5);
        assert!(result.is_none());
    }

    #[test]
    fn test_portal_system_tick_fade_out_complete() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        system.start_fade_in();
        let hitbox = Rect {
            x: 160.0,
            y: 160.0,
            w: 16.0,
            h: 16.0,
        };
        assert!(system.tick(0.016, hitbox).is_none());
        assert_eq!(system.fade_state, FadeState::FadingIn);
        assert!(system.fade_alpha > 0.0 && system.fade_alpha < 1.0);
        let result = system.tick(0.2, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert_eq!(system.fade_alpha, 1.0);
        // Returns None since start_fade_in doesn't set a pending portal
        assert!(result.is_none());
        assert!(system.pending.is_none());
    }

    #[test]
    fn test_portal_system_tick_fade_in() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        system.start_fade_in();
        let hitbox = Rect {
            x: 0.0,
            y: 0.0,
            w: 9.0,
            h: 9.0,
        };
        system.tick(0.1, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingIn);
        assert_eq!(system.fade_alpha, 0.5);
    }

    #[test]
    fn test_portal_system_tick_fade_in_complete() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        system.start_fade_in();
        let hitbox = Rect {
            x: 160.0,
            y: 160.0,
            w: 16.0,
            h: 16.0,
        };
        system.tick(0.016, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingIn);
        assert!(system.fade_alpha < 1.0);
        // FadingIn completes but there's no pending portal (start_fade_in doesn't set one)
        let result = system.tick(0.2, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert_eq!(system.fade_alpha, 1.0);
        // Returns None since no pending was set by start_fade_in
        assert!(result.is_none());
    }
}
