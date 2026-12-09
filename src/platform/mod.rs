// src/platform/mod.rs - Camada imperativa do shell (ÚNICA camada com macroquad além main.rs)

pub mod camera;
pub mod input;
pub mod render;

/// Exporta todas as funções de plataforma para uso em main.rs.
pub use camera::create_camera;
pub use input::{poll_commands, read_movement_input};
pub use render::{draw_damage_popup, draw_ui, draw_world};
