use serde::{Deserialize, Serialize};
use super::{coords, tile_grid};
use crate::core::grid::coords::TILE_SIZE;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub x: i32,
    pub y: i32,
    pub direction: Direction,
}

impl Player {
    pub fn new(x: i32, y: i32, direction: Direction) -> Self {
        Self { x, y, direction }
    }

    pub fn try_move_dir(&mut self, world: &tile_grid::TileGrid, dir: Direction) -> bool {
        let (dx, dy) = dir.delta_pixels();
        self.try_move(world, dx, dy)
    }

    pub fn try_move(&mut self, world: &tile_grid::TileGrid, dx: i32, dy: i32) -> bool {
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

        self.direction = new_dir;

        let new_x = self.x + dx;
        let new_y = self.y + dy;

        if !world.is_within_bounds(new_x, new_y) {
            return false;
        }

        let Some((tx, ty)) = coords::pixel_to_tile(new_x, new_y) else {
            return false;
        };

        if !world.bounds.contains(tx, ty) || world.is_solid_at(tx, ty) {
            return false;
        }

        self.x = new_x;
        self.y = new_y;
        true
    }
}

#[cfg(test)] #[allow(clippy::unwrap_used)] #[allow(clippy::expect_used)]
#[path = "collision_tests.rs"]
mod collision_tests;
