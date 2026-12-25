use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Default)]
pub struct SpawnPoint {
    pub x: u32,
    pub y: u32,
}

/// Parse e valida string JSON em MapData.
/// Valida: width > 0, height > 0, count == width × height, tiles em 0..=8, spawn dentro bounds em tile caminhável.
pub fn parse_map(raw: &str) -> Result<MapDataWithPortals, String> {
    let map: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to deserialize JSON: {}", e))?;

    let width_val = map.get("width").ok_or("Missing 'width' field")?;
    let height_val = map.get("height").ok_or("Missing 'height' field")?;
    let spawn_val = map.get("spawn").ok_or("Missing 'spawn' field")?;
    let grid_val = map.get("grid").ok_or("Missing 'grid' field")?;

    if !width_val.is_number() {
        return Err("'width' must be a number".to_string());
    }
    let width: u32 = width_val.as_u64().unwrap_or(0) as u32;
    if width == 0 {
        return Err("Width must be greater than 0".to_string());
    }

    if !height_val.is_number() {
        return Err("'height' must be a number".to_string());
    }
    let height: u32 = height_val.as_u64().unwrap_or(0) as u32;
    if height == 0 {
        return Err("Height must be greater than 0".to_string());
    }

    if !spawn_val.is_object() {
        return Err("'spawn' must be an object with 'x' and 'y' fields".to_string());
    }
    let x_val = spawn_val.get("x").ok_or("'spawn.x' field missing")?;
    let y_val = spawn_val.get("y").ok_or("'spawn.y' field missing")?;

    if !x_val.is_number() {
        return Err("'spawn.x' must be a number".to_string());
    }
    if !y_val.is_number() {
        return Err("'spawn.y' must be a number".to_string());
    }
    let spawn_x: u32 = x_val.as_u64().unwrap_or(0) as u32;
    let spawn_y: u32 = y_val.as_u64().unwrap_or(0) as u32;

    let grid_arr = grid_val.as_array().ok_or("'grid' must be an array")?;
    let expected_count = (width as usize) * (height as usize);
    let actual_count = grid_arr.len();

    if actual_count != expected_count {
        return Err(format!(
            "Grid count ({}) does not match width × height ({})",
            actual_count, expected_count
        ));
    }

    let mut grid = Vec::with_capacity(expected_count);
    for (i, tile) in grid_arr.iter().enumerate() {
        let tile_id = tile
            .as_u64()
            .ok_or_else(|| format!("Tile at index {} is not a valid non-negative integer", i))?;

        if tile_id > 10 {
            return Err(format!(
                "Invalid tile ID {} at index {}. Only 0..=10 are allowed.",
                tile_id, i
            ));
        }
        grid.push(tile_id as u8);
    }

    if spawn_x >= width || spawn_y >= height {
        return Err(format!(
            "Spawn point ({}, {}) is outside the map bounds (width={}, height={})",
            spawn_x, spawn_y, width, height
        ));
    }

    let spawn_idx = (spawn_y as usize) * (width as usize) + (spawn_x as usize);
    let spawn_tile = grid[spawn_idx];
    let is_walkable_spawn = matches!(spawn_tile, 0 | 1 | 6 | 8);
    if !is_walkable_spawn {
        return Err(format!(
            "Spawn point ({}, {}) is on a blocked tile (ID {}) instead of walkable terrain",
            spawn_x, spawn_y, spawn_tile
        ));
    }

    Ok(MapDataWithPortals {
        name: "unknown".to_string(),
        width,
        height,
        spawn: SpawnPoint {
            x: spawn_x,
            y: spawn_y,
        },
        grid,
        portals: Vec::new(),
    })
}

#[path = "map/map_portals.rs"]
pub mod map_portals;

pub use map_portals::{
    MapDataWithPortals, parse_map_index, parse_map_with_portals, PortalData,
};
