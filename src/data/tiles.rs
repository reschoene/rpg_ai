use crate::core::grid::world::Tile;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct TileDef {
    /// Tipo de tile (ex: "wall", "floor", etc.).
    pub kind: String,

    /// Se o tile é uma parede sólida que impede movimento.
    pub is_wall: bool,

    /// Índice do sprite a usar para renderização deste tile (se houver).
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

#[cfg(test)]
#[path = "tiles_tests.rs"]
mod tiles_tests;
