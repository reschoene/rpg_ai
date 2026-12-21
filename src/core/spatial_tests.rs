#[cfg(test)]
mod tests {
    use crate::core::grid::collision::Rect;
    use crate::core::portal::{FadeState, Portal, PortalSystem};

    #[test]
    fn test_portal_system_tick_idle_no_overlap() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        let hitbox = Rect {
            x: 100.0,
            y: 100.0,
            w: 16.0,
            h: 16.0,
        };
        let result = system.tick(0.016, hitbox);
        assert_eq!(system.can_trigger, true);
        assert!(result.is_none());
    }

    #[test]
    fn test_portal_system_tick_idle_with_overlap() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        let hitbox = Rect {
            x: 10.0,
            y: 10.0,
            w: 16.0,
            h: 16.0,
        };
        system.can_trigger = true;
        let result = system.tick(0.016, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert_eq!(system.fade_alpha, 0.0);
        assert!(system.pending.is_some());
        assert!(result.is_none());
    }

    #[test]
    fn test_portal_system_anti_loop() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 1,
            target_x: 1,
            target_y: 1,
        }];
        let mut system = PortalSystem::new(portals);
        let hitbox = Rect {
            x: 10.0,
            y: 10.0,
            w: 16.0,
            h: 16.0,
        };
        system.can_trigger = true;
        system.tick(0.016, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert!(!system.can_trigger);
        system.tick(0.016, hitbox);
        assert!(!system.can_trigger);
    }

    #[test]
    fn test_portal_system_anti_loop_resets() {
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
            x: 10.0,
            y: 10.0,
            w: 16.0,
            h: 16.0,
        };
        system.tick(0.2, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert!(!system.can_trigger);
        let far_hitbox = Rect {
            x: 0.0,
            y: 0.0,
            w: 9.0,
            h: 9.0,
        };
        system.tick(0.016, far_hitbox);
        assert_eq!(system.can_trigger, true);
    }

    #[test]
    fn test_portal_system_target_coordinates() {
        let portals = vec![Portal {
            x: 10,
            y: 10,
            target_map_id: 2,
            target_x: 5,
            target_y: 3,
        }];
        let mut system = PortalSystem::new(portals);
        system.start_fade_in();
        let hitbox = Rect {
            x: 10.0,
            y: 10.0,
            w: 16.0,
            h: 16.0,
        };
        // First tick transitions to FadingOut
        system.tick(0.016, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        // Complete the fade-out - now returns pending with target coordinates
        let pending = system.tick(0.2, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert_eq!(system.fade_alpha, 1.0);
        assert_eq!(pending.map(|p| p.target_map_id), Some(2));
        assert_eq!(pending.map(|p| p.target_x), Some(5));
        assert_eq!(pending.map(|p| p.target_y), Some(3));
    }
}
