#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::core::event::GameEvent;
    use crate::core::world::WorldState;
    use serde_json;

    #[test]
    fn test_apply_map_transition_updates_grid_and_player() {
        let map_json = r#"{"width":5,"height":3,"spawn":{"x":2,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}"#;

        let mut state = WorldState::with_map(map_json).unwrap();
        let target_map_json = r#"{"width":5,"height":3,"spawn":{"x":2,"y":1},"grid":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"name":"new_map","portals":[]}"#;

        state.apply_map_transition(serde_json::from_str(target_map_json).unwrap(), Some((2, 1)));

        assert_eq!(state.grid.width_tiles, 5);
        assert_eq!(state.grid.height_tiles, 3);
        assert_eq!(state.player.x, 32);
        assert_eq!(state.player.y, 16);
    }

    #[test]
    fn test_apply_map_transition_sets_spawn_from_target() {
        let map_json = r#"{"width":5,"height":3,"spawn":{"x":0,"y":0},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"name":"old_map","portals":[]}"#;
        let mut state = WorldState::with_map(map_json).unwrap();

        let target_map_json = r#"{"width":4,"height":4,"spawn":{"x":3,"y":3},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"name":"target_map","portals":[]}"#;

        state.apply_map_transition(serde_json::from_str(target_map_json).unwrap(), Some((3, 3)));

        assert_eq!(state.player.x, 48);
        assert_eq!(state.player.y, 48);
    }


    #[test]
    fn test_set_error_popup_cancels_active_fade() {
        let mut state = WorldState::new(vec![]);
        state.portals.start_fade_in();
        assert!(state.portals.is_blocking_movement());

        state.set_error_popup(String::from("Map not found"));

        assert!(!state.portals.is_blocking_movement());
        assert_eq!(state.get_error_popup(), Some("Map not found"));
        assert!(state.is_error_popup_active());
    }

    #[test]
    fn test_new_world_has_no_error_popup() {
        let state = WorldState::new(vec![]);
        assert_eq!(state.get_error_popup(), None);
        assert!(!state.is_error_popup_active());
    }

    #[test]
    fn test_tick_emits_portal_triggered_on_overlap() {
        let grid = serde_json::Value::Array(std::iter::repeat_n(serde_json::Value::Number(0.into()), 100).collect());
        let portals = serde_json::Value::Array(vec![serde_json::json!({
            "x": 5, "y": 5, "target_map_id": 1, "target_x": 2, "target_y": 2
        })]);
        let map_json = serde_json::json!({
            "width": 10, "height": 10, "spawn": {"x": 5, "y": 5},
            "grid": grid, "name": "village", "portals": portals
        });
        let mut state = WorldState::with_map(&map_json.to_string()).unwrap();
        state.portals.can_trigger = true;
        state.portals.just_teleported = true;

        // Player começa sobre o portal de destino (5,5) → não dispara imediatamente
        let events_1 = state.tick(1.0, &[]);
        assert!(!events_1.iter().any(|e| matches!(e, GameEvent::PortalTriggered { .. })));
        let events_2 = state.tick(1.0, &[]);
        assert!(!events_2.iter().any(|e| matches!(e, GameEvent::PortalTriggered { .. })));

        // Player sai do portal → flag resetada → dispara no próximo tick
        state.portals.just_teleported = false;
        // Mover player para longe do portal (5,5) → para (100, 100)
        state.player.x = 100;
        state.player.y = 100;
        let events_3 = state.tick(1.0, &[]);
        assert!(events_3.contains(&GameEvent::PortalTriggered {
            target_map_id: 1,
            target_x: 2,
            target_y: 2,
        }));
    }

    #[test]
    fn test_apply_map_transition_places_player_at_target_coordinates() {
        let map_json = r#"{"width":6,"height":4,"spawn":{"x":2,"y":2},"grid":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,0,0,0,0,0,0,0,0],"name":"test_map","portals":[]}"#;
        let mut state = WorldState::with_map(map_json).unwrap();
        let target_map_json = r#"{"width":5,"height":3,"spawn":{"x":1,"y":1},"grid":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"name":"forest","portals":[]}"#;

        state.apply_map_transition(serde_json::from_str(target_map_json).unwrap(), Some((1, 1)));

        assert_eq!(state.player.x, 16);
        assert_eq!(state.player.y, 16);
    }
}
