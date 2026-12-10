// src/core/grid/world.rs - Lógica pura de grid determinístico (proibido importar macroquad)

use crate::core::grid::coords; // Re-export coordinate conversion functions

/// Constantes do sistema de grid - viewport virtual 320x180 com tiles 16x16px
pub const TILE_SIZE: i32 = coords::TILE_SIZE;
pub const WORLD_WIDTH_TILES: u32 = coords::WORLD_WIDTH_TILES;
pub const WORLD_HEIGHT_TILES: u32 = coords::WORLD_HEIGHT_TILES;

/// Limites do mundo em coordenadas de tile (exclusivo)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBounds {
    pub left_tile: u32,      // Tile mais ocidental válido
    pub right_tile: u32,     // Tile mais oriental válido  
    pub top_tile: u32,       // Tile mais setentrional válido
    pub bottom_tile: u32,    // Tile mais meridional válido
}

impl WorldBounds {
    /// Cria bounds fixos para viewport 320x180 com tiles de 16px
    pub fn new() -> Self {
        // Fixed bounds: (0, 0) to (WORLD_WIDTH_TILES-1, WORLD_HEIGHT_TILES-1)  
        WorldBounds {
            left_tile: 0,
            right_tile: WORLD_WIDTH_TILES - 1,
            top_tile: 0,
            bottom_tile: WORLD_HEIGHT_TILES - 1, // last valid tile index = 10 for height=11
        }
    }

    /// Verifica se coordenada de tile está dentro dos bounds do mundo
    pub fn contains(&self, x: u32, y: u32) -> bool {
        // Simple range check for fixed world bounds  
        x <= self.right_tile && y <= self.bottom_tile
    }

    /// Retorna dimensões em pixels do mundo visível
    pub fn pixel_dimensions(&self) -> (i32, i32) {
        // Fixed dimensions: 20 tiles × 16px = 320px width, 11 tiles × 16px = 176px height  
        (((WORLD_WIDTH_TILES as u64 * TILE_SIZE as u64).try_into().unwrap()), 
         ((WORLD_HEIGHT_TILES as u64 * TILE_SIZE as u64).try_into().unwrap()))
    }

    /// Retorna bounds em pixels para renderização - simplificado sem casts ou unwrap desnecessários
    pub fn pixel_bounds(&self) -> (i32, i32, i32, i32) { // x, y, w, h
        let width = WORLD_WIDTH_TILES as u64;
        let height = WORLD_HEIGHT_TILES as u64;
        
        ((0), 
         (0), 
         ((width * TILE_SIZE as u64).try_into().unwrap()),   // safe overflow guard  
         ((height * TILE_SIZE as u64).try_into().unwrap()))
    }

    /// Retorna número total de tiles no mundo
    pub fn tile_count(&self) -> usize {
        let width = WORLD_WIDTH_TILES as u64;
        
        ((width * WORLD_HEIGHT_TILES as u64).min(u32::MAX as u64)) as usize // safe overflow guard  
    }

}


/// Implementação Default para WorldBounds (clippy suggestion)
#[allow(clippy::new_without_default)]
impl Default for WorldBounds {
    fn default() -> Self {
        Self::new()
    }
}



/// Representa um tile individual no mundo 2D
#[derive(Debug, Clone, Copy, PartialEq, Default)] // Derive default para Tile (clippy suggestion)
pub struct Tile {
    pub id: u32,                    // unique identifier per tile
    pub is_wall: bool,              // collision flag (parede/sólido)
    pub sprite_index: Option<u8>,   // placeholder texture index (None = empty)
}



/// Implementação Default redundante removida - agora usando #[derive(Default)] acima.
/// Mundo grid determinístico com world bounds fixos (20×11 tiles)
#[derive(Debug, Clone)]
pub struct GridWorld {
    pub tiles: Vec<Tile>,           // [y * WORLD_WIDTH + x] flat vec, 16x16 px cada tile
    pub bounds: WorldBounds,        // (0..=WORLD_WIDTH_TILES-1) × (0..=WORLD_HEIGHT_TILES-1)
}

impl Default for GridWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// Cria novo mundo grid com tiles vazios e world bounds fixos para viewport 320x180
impl GridWorld {
    /// Inicializa grid vazio com dimensões padrão (20×11 tiles)
    pub fn new() -> Self {
        let width = WORLD_WIDTH_TILES as usize;
        let height = WORLD_HEIGHT_TILES as usize;
        
        // Flat vec: [y * WIDTH + x] para acesso bidimensional via índice linear  
        let mut tiles = Vec::with_capacity(width * height);
        
        for _ in 0..height {
            for _ in 0..width {
                tiles.push(Tile::default());
            }
        }
        
        GridWorld {
            tiles,
            bounds: WorldBounds::new(),
        }
    }

    /// Cria grid com layout inicial (ex: paredes nas bordas)
    pub fn with_layout(layout_fn: impl FnOnce(&mut [Tile])) -> Self {
        let mut world = GridWorld::new();
        
        // Layout function receives flat vec, converts to 2D coordinates internally  
        layout_fn(world.tiles.as_mut_slice());
        
        world
    }

    /// Retorna referência ao tile em (x, y) ou None se fora de bounds
    pub fn get_tile(&self, x: u32, y: u32) -> Option<&Tile> {
        let width = WORLD_WIDTH_TILES as usize;

        
        // Simple range check for fixed world bounds  
        if x <= self.bounds.right_tile && y <= self.bounds.bottom_tile {
            Some(&self.tiles[y as usize * width + x as usize])
        } else {
            None
        }
    }

    /// Retorna referência mutável ao tile em (x, y) ou None se fora de bounds  
    pub fn get_tile_mut(&mut self, x: u32, y: u32) -> Option<&mut Tile> {
        let width = WORLD_WIDTH_TILES as usize;
        
        // Simple range check for fixed world bounds  
        if x <= self.bounds.right_tile && y <= self.bounds.bottom_tile {
            Some(&mut self.tiles[y as usize * width + x as usize])
        } else {
            None
        }
    }

    /// Verifica se tile em (x, y) é sólido (parede ou obstáculo)  
    pub fn is_solid_at(&self, x: u32, y: u32) -> bool {
        self.get_tile(x, y).map(|t| t.is_wall).unwrap_or(false)
    }

    /// Verifica se posição pixel está dentro do mundo visível (0..=319, 0..=175)  
    pub fn is_within_bounds(&self, px: i32, py: i32) -> bool {
        // Fixed world dimensions for our grid: width = 20 * 16 = 320px, height = 11 * 16 = 176px  
        (0..320).contains(&px) && (0..176).contains(&py)
    }

    /// Retorna dimensões em pixels do mundo visível - delega para bounds
    pub fn pixel_dimensions(&self) -> (i32, i32) {
        self.bounds.pixel_dimensions()
    }

    /// Retorna bounds em pixels para renderização - simplificado sem casts ou unwrap desnecessários
    pub fn pixel_bounds(&self) -> (i32, i32, i32, i32) { // x, y, w, h
        self.bounds.pixel_bounds()
    }

}


#[cfg(test)]
#[path = "world_tests.rs"]
mod world_tests;
