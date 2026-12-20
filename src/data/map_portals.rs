use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct PortalData {
    pub x: i32,
    pub y: i32,
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MapDataWithPortals {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub spawn: crate::data::map::SpawnPoint,
    pub grid: Vec<u8>,
    pub portals: Vec<PortalData>,
}

/// Valida coordenadas de portal dentro dos bounds do mapa e verifica tile caminhável na origem.
/// Retorna erro se portal está fora dos limites, em parede, ou tem coordenadas de destino inválidas.
fn validate_portal(
    portal: &PortalData,
    width: u32,
    height: u32,
    grid: &[u8],
) -> Result<(), String> {
    if portal.x as u32 >= width || portal.y as u32 >= height {
        return Err(format!(
            "Portal at ({}, {}) is outside map bounds (width={}, height={})",
            portal.x, portal.y, width, height
        ));
    }
    let idx = (portal.y as usize) * (width as usize) + (portal.x as usize);
    let tile = grid[idx];
    let is_walkable = matches!(tile, 0 | 1 | 6 | 8);
    if !is_walkable {
        return Err(format!(
            "Portal at ({}, {}) is on a blocked tile (ID {}) instead of walkable terrain",
            portal.x, portal.y, tile
        ));
    }
    if portal.target_x < 0 || portal.target_y < 0 {
        return Err(format!(
            "Portal at ({}, {}) has invalid target coordinates (x={}, y={})",
            portal.x, portal.y, portal.target_x, portal.target_y
        ));
    }
    Ok(())
}

/// Parseia string JSON de um mapa individual com portais, validando bounds e tiles caminháveis.
pub fn parse_map_with_portals(raw: &str) -> Result<MapDataWithPortals, String> {
    let map: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to deserialize JSON: {}", e))?;

    let name_val = map.get("name").ok_or("Missing 'name' field")?;
    let name = name_val.as_str().ok_or("'name' must be a string")?;

    let width_val = map.get("width").ok_or("Missing 'width' field")?;
    let height_val = map.get("height").ok_or("Missing 'height' field")?;
    let spawn_val = map.get("spawn").ok_or("Missing 'spawn' field")?;
    let grid_val = map.get("grid").ok_or("Missing 'grid' field")?;
    let portals_val = map.get("portals").ok_or("Missing 'portals' field")?;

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
    if !x_val.is_number() || !y_val.is_number() {
        return Err("'spawn.x' and 'spawn.y' must be numbers".to_string());
    }
    let spawn_x: u32 = x_val.as_u64().unwrap_or(0) as u32;
    let spawn_y: u32 = y_val.as_u64().unwrap_or(0) as u32;

    let grid_arr = grid_val.as_array().ok_or("'grid' must be an array")?;
    let expected_count = (width as usize) * (height as usize);
    if grid_arr.len() != expected_count {
        return Err(format!(
            "Grid count ({}) does not match width × height ({})",
            grid_arr.len(),
            expected_count
        ));
    }
    let grid: Vec<u8> = grid_arr
        .iter()
        .enumerate()
        .map(|(i, tile)| {
            let tile_id =
                tile.as_u64().ok_or_else(|| format!("Tile at index {} is not a valid integer", i))?;
            if tile_id > 8 {
                return Err(format!(
                    "Invalid tile ID {} at index {}. Only 0..=8 are allowed.",
                    tile_id, i
                ));
            }
            Ok(tile_id as u8)
        })
        .collect::<Result<Vec<u8>, String>>()?;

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

    let mut portals: Vec<PortalData> = Vec::new();
    if let Some(arr) = portals_val.as_array() {
        for (i, p) in arr.iter().enumerate() {
            let portal: PortalData = serde_json::from_value(p.clone())
                .map_err(|e| format!("Failed to deserialize portal {}: {}", i, e))?;
            validate_portal(&portal, width, height, &grid)?;
            portals.push(portal);
        }
    }

    Ok(MapDataWithPortals {
        name: name.to_string(),
        width,
        height,
        spawn: crate::data::map::SpawnPoint {
            x: spawn_x,
            y: spawn_y,
        },
        grid,
        portals,
    })
}

/// Parseia string JSON de índice de mapas: HashMap<String, String> de ID para caminho relativo.
/// Retorna erro se chaves não convertam para u8 válido ou caminhos vazios.
pub fn parse_map_index(raw: &str) -> Result<std::collections::HashMap<u8, String>, String> {
    let index: std::collections::HashMap<String, String> = serde_json::from_str(raw)
        .map_err(|e| format!("Failed to deserialize JSON: {}", e))?;

    let mut result = std::collections::HashMap::with_capacity(index.len());
    for (key, path) in index {
        if path.is_empty() {
            return Err(format!("Map with id '{}' has empty path", key));
        }
        let id: u8 = key
            .parse()
            .map_err(|_| format!("Invalid map id '{}': must be a number", key))?;
        result.insert(id, path);
    }
    Ok(result)
}
