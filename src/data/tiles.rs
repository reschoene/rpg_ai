use crate::core::grid::world::Tile;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct TileDef {
    pub kind: String,
    pub is_wall: bool,
    pub sprite_index: Option<u8>,
}

impl TileDef {
    pub fn to_tile(&self, id: u32) -> Tile {
        Tile {
            id,
            is_wall: self.is_wall,
            sprite_index: self.sprite_index,
        }
    }
}

pub fn load_tile_defs(path: &str) -> Result<Vec<TileDef>, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_tile_defs() {
        let json = r#"[
            {"kind": "floor", "is_wall": false, "sprite_index": 0},
            {"kind": "wall", "is_wall": true, "sprite_index": 1}
        ]"#;
        let defs: Vec<TileDef> = serde_json::from_str(json).expect("valid json");
        assert_eq!(defs.len(), 2);
        assert!(defs[1].is_wall);
    }
}
