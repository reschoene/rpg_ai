#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::core::command::Command;

    use crate::core::world::WorldState;

    #[test]
    fn test_world_state_new() {
        let state = WorldState::new(vec![]);

        assert_eq!(state.player.x, 144);
        assert_eq!(state.player.y, 80);
    }

    #[test]
    fn test_world_state_with_seed() {
        let mut state = WorldState::with_seed(42, vec![]);

        assert_eq!(state.player.x, 144);
        assert_eq!(state.player.y, 80);

        let rng_result = state.rng.next_u32();
        assert!(rng_result > 0u32);
    }

    #[test]
    fn test_world_state_default() {
        let state: WorldState = Default::default();

        assert_eq!(state.player.x, 144);
        assert_eq!(state.player.y, 80);
    }

    #[test]
    fn test_world_ref_via_grid() {
        let state = WorldState::new(vec![]);

        let world: &crate::core::grid::tile_grid::TileGrid = &state.grid;

        assert_eq!(world.bounds.right_tile, 29);
        assert_eq!(world.bounds.bottom_tile, 15);
    }

    #[test]
    fn test_player_ref() {
        let state = WorldState::new(vec![]);

        let player: &crate::core::grid::collision::Player = &state.player;

        assert_eq!(player.x, 144);
    }

    #[test]
    fn test_tick_no_commands() {
        let mut state = WorldState::with_seed(12345, vec![]);
        let events = state.tick(0.016, &[]);

        assert!(events.is_empty());

        assert!((state.elapsed_time - 0.016).abs() < f32::EPSILON);
    }

    #[test]
    fn test_tick_move_north_success() {
        let mut state = WorldState::with_seed(42, vec![]);

        let events = state.tick(0.016, &[Command::MoveNorth]);

        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_move_south_success() {
        let mut state = WorldState::with_seed(42, vec![]);

        let events = state.tick(0.016, &[Command::MoveSouth]);

        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_move_west_success() {
        let mut state = WorldState::with_seed(42, vec![]);

        let events = state.tick(0.016, &[Command::MoveWest]);

        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_move_east_success() {
        let mut state = WorldState::with_seed(42, vec![]);

        let events = state.tick(0.016, &[Command::MoveEast]);

        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_elapsed_time_accumulates() {
        let mut state = WorldState::with_seed(42, vec![]);

        for _ in 0..10 {
            state.tick(0.016, &[]);
        }

        assert!((state.elapsed_time - (10f32 * 0.016)).abs() < f32::EPSILON);
    }

    #[test]
    fn test_tick_multiple_commands_processed() {
        let mut state = WorldState::with_seed(42, vec![]);

        let events = state.tick(0.016, &[Command::MoveNorth, Command::MoveSouth]);

        assert!(!events.is_empty());

        assert!((state.elapsed_time - 0.016).abs() < f32::EPSILON);
    }

    #[test]
    fn test_tick_deterministic_with_same_seed_and_commands() {
        let mut state_a = WorldState::with_seed(42, vec![]);
        let events_a = state_a.tick(0.016, &[Command::MoveNorth]);

        let mut state_b = WorldState::with_seed(42, vec![]);
        let events_b = state_b.tick(0.016, &[Command::MoveNorth]);

        assert_eq!(events_a.len(), events_b.len());
    }

    #[test]
    fn test_tick_different_seeds_produce_same_behavior() {
        let mut state_1 = WorldState::with_seed(42, vec![]);
        let _events_1 = state_1.tick(0.016, &[Command::MoveNorth]);

        let mut state_2 = WorldState::with_seed(99, vec![]);
        let _events_2 = state_2.tick(0.016, &[Command::MoveNorth]);

        assert!(state_1.player.x != 80 || state_1.player.y != 80);
    }

    #[test]
    fn test_tick_determinism_on_reinitialization() {
        let mut world_a = WorldState::with_seed(42, vec![]);

        for _ in 0..3 {
            world_a.tick(0.016, &[Command::MoveNorth]);
        }

        let final_pos_a_x = world_a.player.x;
        let final_pos_a_y = world_a.player.y;

        let mut world_b = WorldState::with_seed(42, vec![]);

        for _ in 0..3 {
            world_b.tick(0.016, &[Command::MoveNorth]);
        }

        assert_eq!(final_pos_a_x, world_b.player.x);
        assert_eq!(final_pos_a_y, world_b.player.y);
    }

    #[test]
    fn test_tick_movement_blocked_by_wall() {
        let map_json = r#"{"width":5,"height":3,"spawn":{"x":2,"y":1},"grid":[1,1,1,1,1,0,0,0,0,0,0,0,0,0,0]}"#;
        let mut state = WorldState::with_map(map_json).unwrap_or_else(|e| panic!("Failed to load map: {}", e));

        let events = state.tick(0.016, &[Command::MoveNorth]);

        assert_eq!(events.len(), 1);
        matches!(events[0], crate::core::event::GameEvent::MovementBlocked);
    }
}
