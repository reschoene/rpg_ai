use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct SpawnPoint {
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapData {
    pub width: u32,
    pub height: u32,
    pub spawn: SpawnPoint,
    pub grid: Vec<u8>,
}

/// Parse e valida string JSON em MapData.
/// Valida: width > 0, height > 0, count == width × height, tiles em {0 | 1}, spawn dentro bounds em tile 0.
pub fn parse_map(raw: &str) -> Result<MapData, String> {
    let map: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to deserialize JSON: {}", e))?;

    let width_val = map.get("width")
        .ok_or("Missing 'width' field")?;
    let height_val = map.get("height")
        .ok_or("Missing 'height' field")?;
    let spawn_val = map.get("spawn")
        .ok_or("Missing 'spawn' field")?;
    let grid_val = map.get("grid")
        .ok_or("Missing 'grid' field")?;

    if !width_val.is_number() {
        return Err("'width' must be a number".to_string());
    }
    let width: u32 = width_val.as_f64().unwrap_or(0.0) as u32;
    if width == 0 {
        return Err("Width must be greater than 0".to_string());
    }

    if !height_val.is_number() {
        return Err("'height' must be a number".to_string());
    }
    let height: u32 = height_val.as_f64().unwrap_or(0.0) as u32;
    if height == 0 {
        return Err("Height must be greater than 0".to_string());
    }

    if !spawn_val.is_object() {
        return Err("'spawn' must be an object with 'x' and 'y' fields".to_string());
    }
    let x_val = spawn_val.get("x")
        .ok_or("'spawn.x' field missing")?;
    let y_val = spawn_val.get("y")
        .ok_or("'spawn.y' field missing")?;

    if !x_val.is_number() {
        return Err("'spawn.x' must be a number".to_string());
    }
    if !y_val.is_number() {
        return Err("'spawn.y' must be a number".to_string());
    }
    let spawn_x: u32 = x_val.as_f64().unwrap_or(0.0) as u32;
    let spawn_y: u32 = y_val.as_f64().unwrap_or(0.0) as u32;

    if !grid_val.is_array() {
        return Err("'grid' must be an array".to_string());
    }
    let expected_count = (width as usize) * (height as usize);
    let actual_count = grid_val.as_array().map(|g| g.len()).unwrap_or(0);

    if actual_count != expected_count {
        return Err(format!(
            "Grid count ({}) does not match width × height ({})",
            actual_count, expected_count
        ));
    }

    for (i, tile) in grid_val.as_array().unwrap().iter().enumerate() {
        if !tile.is_number() {
            return Err(format!("Tile at index {} is not a number", i));
        }
        let tile_id: u32 = tile.as_f64().unwrap_or(0.0) as u32;
        if tile_id != 0 && tile_id != 1 {
            return Err(format!(
                "Invalid tile ID {} at index {}. Only 0 (floor) and 1 (wall) are allowed.",
                tile_id, i
            ));
        }
    }

    if spawn_x >= width || spawn_y >= height {
        return Err(format!(
            "Spawn point ({}, {}) is outside the map bounds (width={}, height={})",
            spawn_x, spawn_y, width, height
        ));
    }

    let spawn_idx = (spawn_y as usize) * (width as usize) + (spawn_x as usize);
    if grid_val.as_array().unwrap()[spawn_idx] != 0. {
        return Err(format!(
            "Spawn point ({}, {}) is on a wall tile instead of floor",
            spawn_x, spawn_y
        ));
    }

    Ok(MapData {
        width,
        height,
        spawn: SpawnPoint { x: spawn_x, y: spawn_y },
        grid: Vec::from_iter(grid_val.as_array().unwrap())
            .into_iter()
            .map(|v| v.as_f64().unwrap_or(0.0) as u8)
            .collect(),
    })
}
