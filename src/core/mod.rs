// Lógica pura e determinística do RPG (proibido importar macroquad aqui)

pub mod command;
pub mod event;
pub mod grid;
pub mod rng;
pub mod world;

#[cfg(test)] #[path = "world_tests.rs"] mod world_tests;
#[cfg(test)] #[path = "rng_tests.rs"] mod rng_tests;

