use super::{world, coords}; // Import GridWorld and coordinate conversion functions
use world::TILE_SIZE; // Re-export TILE_SIZE constant from world module


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    South,
    West,
    East,
}

impl Direction {
    pub fn delta_pixels(self) -> (i32, i32) {
        match self {
            Direction::North => (0, -TILE_SIZE),
            Direction::South => (0, TILE_SIZE),
            Direction::West => (-TILE_SIZE, 0),
            Direction::East => (TILE_SIZE, 0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub x: i32,
    pub y: i32,
    pub direction: Direction,
}

impl Player {
    pub fn new(x: i32, y: i32, direction: Direction) -> Self {
        Self { x, y, direction }
    }

    pub fn try_move_dir(&mut self, world: &world::GridWorld, dir: Direction) -> bool {
        let (dx, dy) = dir.delta_pixels();
        self.try_move(world, dx, dy)
    }

    pub fn try_move(&mut self, world: &world::GridWorld, dx: i32, dy: i32) -> bool {
        if (dx != 0 && dy != 0) || (dx == 0 && dy == 0) {
            return false;
        }
        if dx.abs() != TILE_SIZE && dy.abs() != TILE_SIZE {
            return false;
        }

        let new_dir = match (dx.signum(), dy.signum()) {
            (0, -1) => Direction::North,
            (0, 1) => Direction::South,
            (-1, 0) => Direction::West,
            (1, 0) => Direction::East,
            _ => return false,
        };

        let new_x = self.x + dx;
        let new_y = self.y + dy;
        
        if !world.is_within_bounds(new_x, new_y) {
            return false;
        }

        self.direction = new_dir;

        let Some((tx, ty)) = coords::pixel_to_tile(new_x, new_y) else {
            return false;
        };

        if !world.bounds.contains(tx, ty) || world.is_solid_at(tx, ty) {
            self.direction = Direction::South; 
            return false;
        }

        self.x = new_x;
        self.y = new_y;
        true
    }
}


#[cfg(test)]
#[path = "collision_tests.rs"]
mod collision_tests;

