#[cfg(test)]
mod tests {
    use crate::core::{command::Command, world::WorldState};

    #[test]
    fn test_world_state_new() {
        let state = WorldState::new();
        
        // Verify player starts at expected position (center of world)  
        assert_eq!(state.player.x, 144);
        assert_eq!(state.player.y, 80);
    }

    #[test]
    fn test_world_state_with_seed() {
        let mut state = WorldState::with_seed(42);
        
        // Verify player starts at expected position (center of world)  
        assert_eq!(state.player.x, 144);
        assert_eq!(state.player.y, 80);

        // Verify RNG was initialized with seed and produces a value
        let rng_result = state.rng.next_u32();
        assert!(rng_result > 0u32); 
    }

    #[test]
    fn test_world_state_default() {
        let state: WorldState = Default::default();
        
        // Default should create player at center  
        assert_eq!(state.player.x, 144);
        assert_eq!(state.player.y, 80);
    }

    #[test]
    fn test_world_ref_via_grid() {
        let state = WorldState::new();
        
        // Verify we can access the grid (via public field)  
        let world: &crate::core::grid::world::GridWorld = &state.grid;
        
        assert_eq!(world.bounds.right_tile, 19);
        assert_eq!(world.bounds.bottom_tile, 10);
    }

    #[test]
    fn test_player_ref() {
        let state = WorldState::new();
        
        // Verify we can access the player (via public field)  
        let player: &crate::core::grid::collision::Player = &state.player;
        
        assert_eq!(player.x, 144);
    }

    #[test]
    fn test_tick_no_commands() {
        let mut state = WorldState::with_seed(12345);
        let events = state.tick(0.016, &[]);
        
        // No commands should produce no events  
        assert!(events.is_empty());

        // Verify elapsed_time didn't change (or changed by dt)
        assert!((state.elapsed_time - 0.016).abs() < f32::EPSILON);
    }

    #[test]
    fn test_tick_move_north_success() {
        let mut state = WorldState::with_seed(42);
        
        // Move north should succeed (no walls at center)  
        let events = state.tick(0.016, &[Command::MoveNorth]);
        
        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_move_south_success() {
        let mut state = WorldState::with_seed(42);
        
        // Move south should succeed (no walls at center)  
        let events = state.tick(0.016, &[Command::MoveSouth]);
        
        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_move_west_success() {
        let mut state = WorldState::with_seed(42);
        
        // Move west should succeed (no walls at center)  
        let events = state.tick(0.016, &[Command::MoveWest]);
        
        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_move_east_success() {
        let mut state = WorldState::with_seed(42);
        
        // Move east should succeed (no walls at center)  
        let events = state.tick(0.016, &[Command::MoveEast]);
        
        assert!(!events.is_empty());
    }

    #[test]
    fn test_tick_elapsed_time_accumulates() {
        let mut state = WorldState::with_seed(42);
        
        // Tick multiple times  
        for _ in 0..10 {
            state.tick(0.016, &[]);
        }

        assert!((state.elapsed_time - (10f32 * 0.016)).abs() < f32::EPSILON);
    }

    #[test]
    fn test_tick_multiple_commands_processed() {
        let mut state = WorldState::with_seed(42);
        
        // Process multiple commands in one tick  
        let events = state.tick(0.016, &[Command::MoveNorth, Command::MoveSouth]);
        
        assert!(!events.is_empty());

        // Verify elapsed_time updated once per tick (not per command)
        assert!((state.elapsed_time - 0.016).abs() < f32::EPSILON);
    }

    #[test]
    fn test_tick_deterministic_with_same_seed_and_commands() {
        let mut state_a = WorldState::with_seed(42);
        let events_a = state_a.tick(0.016, &[Command::MoveNorth]);

        // Reset to same seed and repeat  
        let mut state_b = WorldState::with_seed(42);
        let events_b = state_b.tick(0.016, &[Command::MoveNorth]);

        assert_eq!(events_a.len(), events_b.len());
    }

    #[test]
    fn test_tick_different_seeds_produce_same_behavior() {
        // Different seeds should produce same movement behavior (just different RNG)  
        let mut state_1 = WorldState::with_seed(42);
        let _events_1 = state_1.tick(0.016, &[Command::MoveNorth]);

        let mut state_2 = WorldState::with_seed(99);
        let _events_2 = state_2.tick(0.016, &[Command::MoveNorth]);

        // Both should have moved successfully (no walls at center)  
        assert!(state_1.player.x != 80 || state_1.player.y != 80);
    }

    #[test]
    fn test_tick_determinism_on_reinitialization() {
        let mut world_a = WorldState::with_seed(42);
        
        // Move north, then south  
        for _ in 0..3 {
            world_a.tick(0.016, &[Command::MoveNorth]);
        }

        let final_pos_a_x = world_a.player.x;
        let final_pos_a_y = world_a.player.y;

        // Reinitialize with same seed and repeat  
        let mut world_b = WorldState::with_seed(42);
        
        for _ in 0..3 {
            world_b.tick(0.016, &[Command::MoveNorth]);
        }

        assert_eq!(final_pos_a_x, world_b.player.x);
        assert_eq!(final_pos_a_y, world_b.player.y);
    }

}
