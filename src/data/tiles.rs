use crate::core::grid::tile_grid::Tile;
use serde::Deserialize;
use std::fs;


#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct TileDef {
    pub kind: String,

    pub is_wall: bool,

    pub sprite_index: Option<u8>,
}

impl TileDef {
    /// Converte uma definição de tile em um objeto Tile pronto para uso no jogo.
    pub fn to_tile(&self, id: u32) -> Tile {
        Tile {
            id,
            is_wall: self.is_wall,
            sprite_index: self.sprite_index,
        }
    }
}

/// Carrega definições de tiles a partir de um arquivo JSON.
pub fn load_tile_defs(path: &str) -> Result<Vec<TileDef>, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}


#[cfg(test)] #[allow(clippy::unwrap_used)] #[allow(clippy::expect_used)]
#[path = "tiles_tests.rs"]
mod tiles_tests;
