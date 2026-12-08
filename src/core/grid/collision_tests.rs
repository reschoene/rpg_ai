// src/core/grid/collision_tests.rs - Testes de colisão e movimento do jogador (extraídos de collision.rs)

use crate::core::grid::{collision, world};
use collision::{Direction, Player};
use world::GridWorld;

mod tests {
    use super::*;

    #[test]
    fn test_orthogonal_movement_four_directions() {
        let world = GridWorld::new();
        let mut player = Player::new(80, 80, Direction::South); // tile (5, 5)

        assert!(player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 64)); // Move para cima na tela: Y diminui

        assert!(player.try_move_dir(&world, Direction::East));
        assert_eq!((player.x, player.y), (96, 64));

        assert!(player.try_move_dir(&world, Direction::South));
        assert_eq!((player.x, player.y), (96, 80)); // Move para baixo na tela: Y aumenta

        assert!(player.try_move_dir(&world, Direction::West));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_diagonal_movement_ignored() {
        let world = GridWorld::new();
        let mut player = Player::new(80, 80, Direction::North);
        assert!(!player.try_move(&world, 16, -16));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_world_bounds_blocking() {
        let world = GridWorld::new();
        let mut player = Player::new(0, 0, Direction::West); // canto superior esquerdo (0, 0)

        assert!(!player.try_move_dir(&world, Direction::West));
        assert!(!player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (0, 0));
    }

    #[test]
    fn test_wall_collision_and_dynamic_removal() {
        let mut world = GridWorld::new();
        // Jogador em (5, 5) = pixel (80, 80); parede ao norte em (5, 4)
        world.get_tile_mut(5, 4).unwrap().is_wall = true;

        let mut player = Player::new(80, 80, Direction::North);
        assert!(!player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 80));

        // Remove a parede e tenta novamente
        world.get_tile_mut(5, 4).unwrap().is_wall = false;
        assert!(player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 64)); // Move para cima na tela: Y diminui
    }

    /// Task 5.1: Testes para cada direção cardinal com cenários livres e bloqueados
    #[test]
    fn test_north_movement_free() {
        let world = GridWorld::new();
        let mut player = Player::new(80, 80, Direction::South); // tile (5, 5)

        assert!(player.try_move_dir(&world, Direction::North));
        assert_eq!((player.x, player.y), (80, 64));
    }

    #[test]
    fn test_north_movement_blocked_by_wall() {
        let mut world = GridWorld::new();
        // Parede em tile (5, 4) ao norte do jogador - player está no tile (5, 5), tentando ir para o tile (5, 4)
        world.get_tile_mut(5, 4).unwrap().is_wall = true;

        let mut player = Player::new(80, 80, Direction::South); // tile (5, 5) em pixel coords
        assert!(!player.try_move_dir(&world, Direction::North));
        // Direção deve ser revertida para South quando o movimento falha (game design)
        assert_eq!(player.direction, Direction::South);
    }

    #[test]
    fn test_south_movement_free() {
        let world = GridWorld::new();
        // Player at tile (5, 5) with initial direction North; moving South should succeed
        // Tile (5, 5) in pixel coords is x=80, y=80. Moving South adds +16 to Y → ends at (80, 96)
        let mut player = Player::new(80, 80, Direction::North);

        assert!(player.try_move_dir(&world, Direction::South));
        assert_eq!((player.x, player.y), (80, 96)); // Move para baixo na tela: Y aumenta
    }

    #[test]
    fn test_south_movement_blocked_by_wall() {
        let mut world = GridWorld::new();
        // Parede em tile (5, 6) ao sul do jogador - player está no tile (5, 5), tentando ir para o tile (5, 6)
        
        let mut player = Player::new(80, 80, Direction::North); // Tile (5, 5) em pixel coords: x=80, y=80
        world.get_tile_mut(5, 6).unwrap().is_wall = true;
        assert!(!player.try_move_dir(&world, Direction::South)); // Falha por parede em tile (5,6) - wall at row 6
        
        // Direção deve ser revertida para South quando o movimento falha (game design)
        assert_eq!(player.direction, Direction::South);
    }

    #[test]
    fn test_east_movement_free() {
        let world = GridWorld::new();
        // Player at tile (4, 5) with initial direction West; moving East should succeed
        // Tile (4, 5) in pixel coords is x=64, y=80. Moving East adds +16 to X → ends at (80, 80)
        let mut player = Player::new(64, 80, Direction::West);

        assert!(player.try_move_dir(&world, Direction::East));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_east_movement_blocked_by_wall() {
        let mut world = GridWorld::new();
        // Parede em tile (6, 5) a leste do jogador - player está no tile (4, 5), tentando ir para o tile (5, 5)
        
        let mut player = Player::new(64, 80, Direction::West); // Tile (4, 5) em pixel coords: x=64, y=80
        world.get_tile_mut(5, 5).unwrap().is_wall = true;
        assert!(!player.try_move_dir(&world, Direction::East));
        // Direção deve ser revertida para South quando o movimento falha (game design)
        assert_eq!(player.direction, Direction::South);
    }

    #[test]
    fn test_west_movement_free() {
        let world = GridWorld::new();
        // Player at tile (6, 5) with initial direction East; moving West should succeed
        // Tile (6, 5) in pixel coords is x=96, y=80. Moving West adds -16 to X → ends at (80, 80)
        let mut player = Player::new(96, 80, Direction::East);

        assert!(player.try_move_dir(&world, Direction::West));
        assert_eq!((player.x, player.y), (80, 80));
    }

    #[test]
    fn test_west_movement_blocked_by_wall() {
        let mut world = GridWorld::new();
        // Parede em tile (5, 5) a oeste do jogador - player está no tile (6, 5), tentando ir para o tile (5, 5)
        
        let mut player = Player::new(96, 80, Direction::East); // Tile (6, 5) em pixel coords: x=96, y=80
        world.get_tile_mut(5, 5).unwrap().is_wall = true;
        assert!(!player.try_move_dir(&world, Direction::West));
        // Direção deve ser revertida para South quando o movimento falha (game design)
        assert_eq!(player.direction, Direction::South);
    }

}
