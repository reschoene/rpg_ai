use crate::core::grid::{collision, tile_grid};
use collision::{Direction, Player};
use tile_grid::TileGrid;

mod tests {
    use super::*;

    #[test]
    fn test_orthogonal_movement_four_directions() {
        let world = TileGrid::default();
        let mut player = Player::new(80, 80, Direction::South);

        assert!(player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 64));

        assert!(player.try_move_dir(&world, Direction::East));
        assert_eq!((player.x, player.y), (96, 64));

        assert!(player.try_move_dir(&world, Direction::South));
        assert_eq!((player.x, player.y), (96, 80));

        assert!(player.try_move_dir(&world, Direction::West));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_diagonal_movement_ignored() {
        let world = TileGrid::default();
        let mut player = Player::new(80, 80, Direction::North);
        assert!(!player.try_move(&world, 16, -16));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_world_bounds_blocking() {
        let world = TileGrid::default();
        let mut player = Player::new(0, 0, Direction::West);

        assert!(!player.try_move_dir(&world, Direction::West));
        assert!(!player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (0, 0));
    }

    #[test]
    fn test_wall_collision_and_dynamic_removal() {
        let mut world = TileGrid::default();
        world.get_tile_mut(5, 4).unwrap_or_else(|| panic!("tile at 5,4 not found")).is_wall = true;

        let mut player = Player::new(80, 80, Direction::North);
        assert!(!player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 80));

        world.get_tile_mut(5, 4).unwrap_or_else(|| panic!("tile at 5,4 not found")).is_wall = false;
        assert!(player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 64));
    }

    #[test]
    fn test_north_movement_free() {
        let world = TileGrid::default();
        let mut player = Player::new(80, 80, Direction::South);

        assert!(player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 64));
    }

    #[test]
    fn test_north_movement_blocked_by_wall() {
        let mut world = TileGrid::default();
        world.get_tile_mut(5, 4).unwrap_or_else(|| panic!("tile at 5,4 not found")).is_wall = true;

        let mut player = Player::new(80, 80, Direction::South);
        assert!(!player.try_move_dir(&world, Direction::North));
        assert_eq!(player.direction, Direction::North); // Mantém direção original quando movimento falha
    }

    #[test]
    fn test_south_movement_free() {
        let world = TileGrid::default();
        let mut player = Player::new(80, 80, Direction::North);

        assert!(player.try_move_dir(&world, Direction::South));
        assert_eq!((player.x, player.y), (80, 96));
    }

    #[test]
    fn test_south_movement_blocked_by_wall() {
        let mut world = TileGrid::default();
        world.get_tile_mut(5, 6).unwrap_or_else(|| panic!("tile at 5,6 not found")).is_wall = true;

        let mut player = Player::new(80, 80, Direction::North);
        assert!(!player.try_move_dir(&world, Direction::South));
        assert_eq!(player.direction, Direction::South); // Tenta mover South, direção muda para South mesmo falhando
    }

    #[test]
    fn test_east_movement_free() {
        let world = TileGrid::default();
        let mut player = Player::new(64, 80, Direction::West);

        assert!(player.try_move_dir(&world, Direction::East));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_east_movement_blocked_by_wall() {
        let mut world = TileGrid::default();
        world.get_tile_mut(5, 5).unwrap_or_else(|| panic!("tile at 5,5 not found")).is_wall = true;

        let mut player = Player::new(64, 80, Direction::West);
        assert!(!player.try_move_dir(&world, Direction::East));
        assert_eq!(player.direction, Direction::East); // Tenta mover East, direção muda para East mesmo falhando
    }

    #[test]
    fn test_west_movement_free() {
        let world = TileGrid::default();
        let mut player = Player::new(96, 80, Direction::East);

        assert!(player.try_move_dir(&world, Direction::West));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_west_movement_blocked_by_wall() {
        let mut world = TileGrid::default();
        world.get_tile_mut(5, 5).unwrap_or_else(|| panic!("tile at 5,5 not found")).is_wall = true;

        let mut player = Player::new(96, 80, Direction::East);
        assert!(!player.try_move_dir(&world, Direction::West));
        assert_eq!(player.direction, Direction::West); // Tenta mover West, direção muda para West mesmo falhando
    }

}
