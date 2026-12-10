mod tests {
    use crate::core::grid::{coords, world}; // Import GridWorld and coordinate conversion functions
    use coords::{TILE_SIZE, WORLD_HEIGHT_TILES, WORLD_WIDTH_TILES}; // Re-export constants
    use world::Tile; // Import Tile type for layout function closure

    #[test]
    fn test_grid_dimensions_20x11() {
        let world = world::GridWorld::new();
        
        assert_eq!(world.bounds.right_tile, 19); // last tile index (exclusive bound)  
        assert_eq!(world.bounds.bottom_tile, 10); // last tile index (exclusive bound) 
        
        let width = WORLD_WIDTH_TILES as usize;
        let height = WORLD_HEIGHT_TILES as usize;
        
        assert_eq!(world.tiles.len(), width * height);
    }

    #[test]
    fn test_world_bounds_320x176() {
        let world = world::GridWorld::new();
        
        // World bounds should be (0, 0) to (320, 176) in pixels  
        let pixel_dims = world.pixel_dimensions();
        assert_eq!(pixel_dims.0, WORLD_WIDTH_TILES as i32 * TILE_SIZE); // 320px width
        assert_eq!(pixel_dims.1, WORLD_HEIGHT_TILES as i32 * TILE_SIZE); // 176px height
        
        let pixel_bounds = world.pixel_bounds();
        assert_eq!(pixel_bounds.0, 0); // x start  
        assert_eq!(pixel_bounds.1, 0); // y start
    }

    #[test]
    fn test_determinism_on_reinitialization() {
        let world1 = world::GridWorld::new();
        let world2 = world::GridWorld::new();
        
        assert_eq!(world1.tiles.len(), world2.tiles.len());
        for (i, t1) in world1.tiles.iter().enumerate() {
            assert_eq!(*t1, *world2.tiles.get(i).unwrap());
        }
    }

    #[test]
    fn test_pixel_to_tile_rounding_17_23_to_1_1() {
        // Scenario: jogador está na posição pixel (17, 23) dentro do grid  
        let result = coords::pixel_to_tile(17, 23);
        
        assert_eq!(result, Some((1, 1))); // floor division: 17/16=1.06->1, 23/16=1.43->1  
    }

    #[test]
    fn test_pixel_to_tile_edge_cases() {
        // Edge case at tile boundary (exactly on line)  
        assert_eq!(coords::pixel_to_tile(0, 0), Some((0, 0)));
        
        // Position just before next tile edge should still map to current tile  
        let result = coords::pixel_to_tile(TILE_SIZE - 1, TILE_SIZE - 1);
        assert_eq!(result, Some((0, 0))); // floor division: (15/16=0.937->0) for both x and y
        
        // Edge case at boundary (exactly on line)  
        let result = coords::pixel_to_tile(TILE_SIZE, TILE_SIZE);
        assert_eq!(result, Some((1, 1))); // exact division: (16/16=1.0->1) for both x and y
        
        // Edge case at boundary (exactly on line)  
        let result = coords::pixel_to_tile(TILE_SIZE - 1, TILE_SIZE);
        assert_eq!(result, Some((0, 1))); // floor division: (15/16=0.937->0, 16/16=1.0->1)
    }

    #[test]
    fn test_pixel_to_tile_negative_values() {
        // Test negative pixel coordinates - function clamps to [0, max] range before conversion
        
        let result = coords::pixel_to_tile(-1, -1);
        assert_eq!(result, Some((0, 0))); // Clamped from (-1,-1) -> (0,0), then /16 = (0,0)
        
        let result = coords::pixel_to_tile(-50, 88);
        assert_eq!(result, Some((0, 5))); // x clamped to 0: -50->0/16=0; y stays at 88/16=5
        
        let result = coords::pixel_to_tile(96, -32);
        assert_eq!(result, Some((6, 0))); // y clamped to 0: 96/16=6; x stays at -32->0/16=0
        
        let result = coords::pixel_to_tile(-100, -100);
        assert_eq!(result, Some((0, 0))); // Both clamped to (0,0) -> /16 = (0,0)
    }

    #[test]
    fn test_is_within_bounds() {
        let world = world::GridWorld::new();
        
        // Valid positions within bounds  
        assert!(world.is_within_bounds(0, 0));
        assert!(world.is_within_bounds(TILE_SIZE - 1, TILE_SIZE - 1));
        assert!(world.is_within_bounds(WORLD_WIDTH_TILES as i32 * TILE_SIZE - 1, 
                                       WORLD_HEIGHT_TILES as i32 * TILE_SIZE - 1)); // last pixel
        
        // Invalid positions outside bounds  
        let neg_x = world.is_within_bounds(-1, 0);
        assert!(!neg_x);
        
        let beyond_width = world.is_within_bounds(WORLD_WIDTH_TILES as i32 * TILE_SIZE, 
                                                   WORLD_HEIGHT_TILES as i32 * TILE_SIZE - 1);
        assert!(!beyond_width);
    }

    #[test]
    fn test_movement_from_corner_positions() {
        // Test movement attempts from corner positions (0,0) and maximum position (19,10)
        
        let world = world::GridWorld::new();
        
        // From top-left corner (tile 0,0), can only move right or down within bounds
        assert!(world.is_within_bounds(8, 0));      // moving "right" from center of tile (0,0) stays in bounds
        assert!(world.is_within_bounds(8, 8));     // moving "down" from center of tile (0,0) stays in bounds
        
        // From bottom-right corner area (tile 19,10), movement should stay within or go out of bounds
        assert!(!world.is_within_bounds(328, 88));   // beyond right edge from max tile x=19
        assert!(!world.is_within_bounds(304, 176 + TILE_SIZE/2));  // beyond bottom edge from max tile y=10
        
        // At maximum valid positions (tile boundaries)
        let max_x = WORLD_WIDTH_TILES as i32 * TILE_SIZE;      // x=320 is the right boundary
        assert!(!world.is_within_bounds(max_x, 88));            // exactly at right edge should be out of bounds
        
        let max_y = WORLD_HEIGHT_TILES as i32 * TILE_SIZE;     // y=176 is the bottom boundary  
        assert!(!world.is_within_bounds(0, max_y));             // exactly at bottom edge should be out of bounds
    }

    #[test]
    fn test_worldbounds_tile_count() {
        let world = world::GridWorld::new();
        
        // Verify tile count matches expected 20x11=220 tiles  
        assert_eq!(world.bounds.tile_count(), WORLD_WIDTH_TILES as usize * WORLD_HEIGHT_TILES as usize);
    }

    #[test]
    fn test_worldbounds_default() {
        let bounds = world::WorldBounds::default();
        
        // Default should create new world with fixed bounds
        assert_eq!(bounds.left_tile, 0);
        assert_eq!(bounds.right_tile, WORLD_WIDTH_TILES - 1);
        assert_eq!(bounds.top_tile, 0);
        assert_eq!(bounds.bottom_tile, WORLD_HEIGHT_TILES - 1);
    }

    #[test]
    fn test_gridworld_with_layout() {
        let _world = world::GridWorld::new();
        
        // Create a simple layout: set some tiles as walls
        let wall_fn = |tiles: &mut [Tile]| {
            // Set tile at (5, 5) as a wall for testing - convert u32 to usize index
            if let Some(tile) = tiles.get_mut((5 * WORLD_WIDTH_TILES + 5) as usize) {
                tile.is_wall = true;
                tile.id = 100;
            }
        };
        
        // Use associated function syntax since with_layout is an impl method that takes &mut self  
        let world_with_layout = world::GridWorld::with_layout(wall_fn);
        
        assert!(world_with_layout.is_solid_at(5, 5));
    }

    #[test]
    fn test_tile_to_pixel_conversion() {
        let result = coords::tile_to_pixel(10, 5);
        
        // Tile (10, 5) should convert to pixel coordinates: x=160, y=80  
        assert_eq!(result, Some((TILE_SIZE * 10_i32, TILE_SIZE * 5)));
    }

    #[test]
    fn test_get_tile_mut() {
        let mut world = world::GridWorld::new();
        
        // Modify a tile via mutable reference
        if let Some(tile) = world.get_tile_mut(0, 0) {
            tile.is_wall = true;
            tile.id = 999;
        }
        
        assert!(world.is_solid_at(0, 0));
    }

}
