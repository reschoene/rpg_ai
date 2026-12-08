mod tests {
    use crate::state::{GameState, GridWorld};
    
    #[test]
    fn test_game_state_new() {
        let state = GameState::new(80, 80);
        
        // Verify player starts at expected position (center of world)  
        assert_eq!(state.player.x, 80);
        assert_eq!(state.player.y, 80);
    }

    #[test]
    fn test_game_state_default_new() {
        let state = GameState::default_new();
        
        // default_new should create a new game with player at center (80, 80)  
        assert_eq!(state.player.x, 80);
        assert_eq!(state.player.y, 80);
    }

    #[test]
    fn test_game_state_default() {
        let state = GameState::default();
        
        // Default should call default_new which creates player at center  
        assert_eq!(state.player.x, 80);
        assert_eq!(state.player.y, 80);
    }

    #[test]
    fn test_world_ref() {
        let state = GameState::default();
        
        // world_ref should return reference to the internal GridWorld  
        let world_ref: &GridWorld = state.world_ref();
        
        assert_eq!(world_ref.bounds.right_tile, 19);
        assert_eq!(world_ref.bounds.bottom_tile, 10);
    }

    #[test]
    fn test_player_ref() {
        let state = GameState::default();
        
        // player_ref should return reference to the internal Player  
        let player_ref: &crate::core::grid::collision::Player = state.player_ref();
        
        assert_eq!(player_ref.x, 80);
    }

}
