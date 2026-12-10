mod tests {
    use crate::core::grid::{coords, world}; // Import GridWorld and coordinate conversion functions
    use coords::{TILE_SIZE, WORLD_HEIGHT_TILES, WORLD_WIDTH_TILES}; // Re-export constants
    use world::Tile; // Import Tile type for layout function closure

    #[test]
    fn test_grid_dimensions_20x11() {
        let world = world::GridWorld::new();

        assert_eq!(world.bounds.right_tile, 19);
        assert_eq!(world.bounds.bottom_tile, 10);

        let width = WORLD_WIDTH_TILES as usize;
        let height = WORLD_HEIGHT_TILES as usize;

        assert_eq!(world.tiles.len(), width * height);
    }

    #[test]
    fn test_world_bounds_320x176() {
        let world = world::GridWorld::new();

        let pixel_dims = world.pixel_dimensions();
        assert_eq!(pixel_dims.0, WORLD_WIDTH_TILES as i32 * TILE_SIZE);
        assert_eq!(pixel_dims.1, WORLD_HEIGHT_TILES as i32 * TILE_SIZE);

        let pixel_bounds = world.pixel_bounds();
        assert_eq!(pixel_bounds.0, 0);
        assert_eq!(pixel_bounds.1, 0);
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
        let result = coords::pixel_to_tile(17, 23);

        assert_eq!(result, Some((1, 1)));
    }

    #[test]
    fn test_pixel_to_tile_edge_cases() {
        assert_eq!(coords::pixel_to_tile(0, 0), Some((0, 0)));

        let result = coords::pixel_to_tile(TILE_SIZE - 1, TILE_SIZE - 1);
        assert_eq!(result, Some((0, 0)));

        let result = coords::pixel_to_tile(TILE_SIZE, TILE_SIZE);
        assert_eq!(result, Some((1, 1)));

        let result = coords::pixel_to_tile(TILE_SIZE - 1, TILE_SIZE);
        assert_eq!(result, Some((0, 1)));
    }

    #[test]
    fn test_pixel_to_tile_negative_values() {
        
        let result = coords::pixel_to_tile(-1, -1);
        assert_eq!(result, Some((0, 0)));

        let result = coords::pixel_to_tile(-50, 88);
        assert_eq!(result, Some((0, 5)));

        let result = coords::pixel_to_tile(96, -32);
        assert_eq!(result, Some((6, 0)));

        let result = coords::pixel_to_tile(-100, -100);
        assert_eq!(result, Some((0, 0)));
    }

    #[test]
    fn test_is_within_bounds() {
        let world = world::GridWorld::new();

        assert!(world.is_within_bounds(0, 0));
        assert!(world.is_within_bounds(TILE_SIZE - 1, TILE_SIZE - 1));
        assert!(world.is_within_bounds(WORLD_WIDTH_TILES as i32 * TILE_SIZE - 1, 
                                       WORLD_HEIGHT_TILES as i32 * TILE_SIZE - 1));

        let neg_x = world.is_within_bounds(-1, 0);
        assert!(!neg_x);

        let beyond_width = world.is_within_bounds(WORLD_WIDTH_TILES as i32 * TILE_SIZE, 
                                                   WORLD_HEIGHT_TILES as i32 * TILE_SIZE - 1);
        assert!(!beyond_width);
    }

    #[test]
    fn test_movement_from_corner_positions() {
        
        let world = world::GridWorld::new();

        assert!(world.is_within_bounds(8, 0));
        assert!(world.is_within_bounds(8, 8));

        assert!(!world.is_within_bounds(328, 88));
        assert!(!world.is_within_bounds(304, 176 + TILE_SIZE/2));

        let max_x = WORLD_WIDTH_TILES as i32 * TILE_SIZE;
        assert!(!world.is_within_bounds(max_x, 88));

        let max_y = WORLD_HEIGHT_TILES as i32 * TILE_SIZE;
        assert!(!world.is_within_bounds(0, max_y));
    }

    #[test]
    fn test_worldbounds_tile_count() {
        let world = world::GridWorld::new();

        assert_eq!(world.bounds.tile_count(), WORLD_WIDTH_TILES as usize * WORLD_HEIGHT_TILES as usize);
    }

    #[test]
    fn test_worldbounds_default() {
        let bounds = world::WorldBounds::default();

        assert_eq!(bounds.left_tile, 0);
        assert_eq!(bounds.right_tile, WORLD_WIDTH_TILES - 1);
        assert_eq!(bounds.top_tile, 0);
        assert_eq!(bounds.bottom_tile, WORLD_HEIGHT_TILES - 1);
    }

    #[test]
    fn test_gridworld_with_layout() {
        let _world = world::GridWorld::new();

        let wall_fn = |tiles: &mut [Tile]| {
            if let Some(tile) = tiles.get_mut((5 * WORLD_WIDTH_TILES + 5) as usize) {
                tile.is_wall = true;
                tile.id = 100;
            }
        };

        let world_with_layout = world::GridWorld::with_layout(wall_fn);

        assert!(world_with_layout.is_solid_at(5, 5));
    }

    #[test]
    fn test_tile_to_pixel_conversion() {
        let result = coords::tile_to_pixel(10, 5);

        assert_eq!(result, Some((TILE_SIZE * 10_i32, TILE_SIZE * 5)));
    }

    #[test]
    fn test_get_tile_mut() {
        let mut world = world::GridWorld::new();

        if let Some(tile) = world.get_tile_mut(0, 0) {
            tile.is_wall = true;
            tile.id = 999;
        }

        assert!(world.is_solid_at(0, 0));
    }

}

