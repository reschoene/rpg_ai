// src/core/grid/coords.rs - Funções púras de conversão entre coordenadas pixel e tile

/// Constantes do sistema de grid - viewport virtual 320x180 com tiles 16x16px
pub const TILE_SIZE: i32 = 16;
pub const WORLD_WIDTH_TILES: u32 = 20;
pub const WORLD_HEIGHT_TILES: u32 = 11;

/// Dimensões máximas em pixels (evita duplicação de cálculo)
pub const MAX_WORLD_WIDTH: i32 = TILE_SIZE * WORLD_WIDTH_TILES as i32;
pub const MAX_WORLD_HEIGHT: i32 = TILE_SIZE * WORLD_HEIGHT_TILES as i32;

/// Converte coordenadas pixel para tile index via floor division (div_euclid).
pub fn pixel_to_tile(px: i32, py: i32) -> Option<(u32, u32)> {
    let max_px = MAX_WORLD_WIDTH;
    let max_py = MAX_WORLD_HEIGHT;

    Some(((px.max(0).min(max_px) / TILE_SIZE) as u32, (py.max(0).min(max_py) / TILE_SIZE) as u32))
}

/// Converte coordenadas de tile para pixel (oposto da conversão acima).
pub fn tile_to_pixel(tx: u32, ty: u32) -> Option<(i32, i32)> {
    let px = tx as i32 * TILE_SIZE;
    let py = ty as i32 * TILE_SIZE;

    Some((px, py))
}

