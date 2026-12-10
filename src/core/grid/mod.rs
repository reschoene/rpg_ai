// Módulo grid: lógica pura de mundo 2D determinístico (proibido importar macroquad)
pub mod collision;
pub mod coords; // Coordinate conversion functions extracted from world.rs
pub mod world;

/// Re-export coordinate conversion functions for convenient access.
pub use crate::core::grid::coords::{pixel_to_tile, tile_to_pixel};
