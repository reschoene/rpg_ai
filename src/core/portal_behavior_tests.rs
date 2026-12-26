#[cfg(test)]
mod tests {
    use crate::core::grid::collision::Rect;
    use crate::core::portal::{FadeState, Portal, PortalSystem};

    #[test]
    fn test_cancel_transition() {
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
        system.cancel_transition();
        assert_eq!(system.fade_state, FadeState::Idle);
        assert_eq!(system.fade_alpha, 0.0);
        assert!(system.can_trigger);
        assert!(system.pending.is_none());
        assert!(!system.triggered_from_spawn);
    }

    #[test]
    fn test_fade_out_not_updated_when_dt_below_threshold() {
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
        system.tick(0.2, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert_eq!(system.fade_alpha, 1.0);
        system.tick(0.008, hitbox);
        assert_eq!(system.fade_alpha, 1.0);
    }

    #[test]
    fn test_fade_out_blocked_ignores_can_trigger() {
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
        system.tick(0.2, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        system.tick(0.1, hitbox);
        assert!(!system.can_trigger);
    }

    #[test]
    fn test_idle_just_teleported_reenables_trigger() {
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
        system.tick(0.2, hitbox);
        assert_eq!(system.fade_state, FadeState::FadingOut);
        assert!(!system.can_trigger);
        system.just_teleported = true;
        let far_hitbox = Rect {
            x: 100.0,
            y: 100.0,
            w: 16.0,
            h: 16.0,
        };
        system.tick(0.016, far_hitbox);
        assert!(system.can_trigger);
    }
}
