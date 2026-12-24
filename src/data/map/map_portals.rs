use serde::Deserialize;
use crate::data::map::SpawnPoint;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Default)]
pub struct PortalData {
    pub x: i32,
    pub y: i32,
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
pub struct MapDataWithPortals {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub spawn: SpawnPoint,
    pub grid: Vec<u8>,
    pub portals: Vec<PortalData>,
}

pub fn parse_map_with_portals(raw: &str) -> Result<MapDataWithPortals, String> {
    let map: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to deserialize JSON: {}", e))?;

    let width_val = map.get("width").ok_or("Missing 'width' field")?;
    let height_val = map.get("height").ok_or("Missing 'height' field")?;
    let spawn_val = map.get("spawn").ok_or("Missing 'spawn' field")?;
    let grid_val = map.get("grid").ok_or("Missing 'grid' field")?;
    let portals_val = map.get("portals");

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

        if tile_id > 63 {
            return Err(format!(
                "Invalid tile ID {} at index {}. Only 0..=63 are allowed.",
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
    let is_walkable_spawn = matches!(spawn_tile, 0 | 1 | 6 | 8 | 9);
    if !is_walkable_spawn {
        return Err(format!(
            "Spawn point ({}, {}) is on a blocked tile (ID {}) instead of walkable terrain",
            spawn_x, spawn_y, spawn_tile
        ));
    }

    let portals = if let Some(portals_val) = portals_val {
        portals_val
            .as_array()
            .map(|arr| arr.as_slice())
            .unwrap_or(&[])
    } else {
        &[]
    };

    let mut parsed_portals = Vec::with_capacity(portals.len());
    for (i, portal) in portals.iter().enumerate() {
        let portal_obj = portal.as_object().ok_or_else(|| format!("Portal {} is not an object", i))?;
        let x_val = portal_obj.get("x").ok_or_else(|| format!("Portal {} missing 'x'", i))?;
        let y_val = portal_obj.get("y").ok_or_else(|| format!("Portal {} missing 'y'", i))?;
        let target_map_id_val = portal_obj.get("target_map_id").ok_or_else(|| format!("Portal {} missing 'target_map_id'", i))?;
        let target_x_val = portal_obj.get("target_x").ok_or_else(|| format!("Portal {} missing 'target_x'", i))?;
        let target_y_val = portal_obj.get("target_y").ok_or_else(|| format!("Portal {} missing 'target_y'", i))?;

        let x: i32 = x_val.as_i64().unwrap_or(0) as i32;
        let y: i32 = y_val.as_i64().unwrap_or(0) as i32;
        let target_map_id: u8 = target_map_id_val.as_u64().unwrap_or(0) as u8;
        let target_x: i32 = target_x_val.as_i64().unwrap_or(0) as i32;
        let target_y: i32 = target_y_val.as_i64().unwrap_or(0) as i32;

        if x < 0 || y < 0 {
            return Err(format!("Portal {} has negative source coordinates ({}, {})", i, x, y));
        }
        if x >= width as i32 || y >= height as i32 {
            return Err(format!(
                "Portal {} at ({}, {}) is outside the map bounds (width={}, height={})",
                i, x, y, width, height
            ));
        }
        let portal_idx = (y as usize) * (width as usize) + (x as usize);
        let portal_tile = grid[portal_idx];
        let is_walkable = matches!(portal_tile, 0 | 1 | 6 | 8 | 9);
        if !is_walkable {
            return Err(format!(
                "Portal {} at ({}, {}) is on a non-walkable tile (ID {})",
                i, x, y, portal_tile
            ));
        }
        if target_x < 0 || target_y < 0 {
            return Err(format!(
                "Portal {} at ({}, {}) has negative target coordinates",
                i, x, y
            ));
        }
        if target_x >= width as i32 || target_y >= height as i32 {
            return Err(format!(
                "Portal {} at ({}, {}) has target coordinates outside the map bounds (width={}, height={})",
                i, x, y, width, height
            ));
        }
        parsed_portals.push(PortalData {
            x,
            y,
            target_map_id,
            target_x,
            target_y,
        });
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
        portals: parsed_portals,
    })
}

pub fn parse_map_index(raw: &str) -> Result<std::collections::HashMap<u8, String>, String> {
    let map: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to deserialize JSON: {}", e))?;

    let mut index = std::collections::HashMap::new();
    for (key, value) in map.as_object().ok_or("'maps.json' must be an object")? {
        let key_u8 = key
            .parse::<u8>()
            .map_err(|_| format!("Invalid map ID '{}'", key))?;
        let path = value.as_str().ok_or_else(|| format!("Value for ID '{}' must be a string", key))?;
        if path.is_empty() {
            return Err(format!("Empty path for map ID '{}'", key));
        }
        index.insert(key_u8, path.to_string());
    }
    Ok(index)
}
