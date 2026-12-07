// src/core/grid/world.rs - Lógica pura de grid determinístico (proibido importar macroquad)

/// Constantes do sistema de grid - viewport virtual 320x180 com tiles 16x16px
pub const TILE_SIZE: i32 = 16;
pub const WORLD_WIDTH_TILES: u32 = 20;
pub const WORLD_HEIGHT_TILES: u32 = 11;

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
    pub tiles: Vec<Tile>,           // [y * WIDTH_TILES + x] flat vec, 16x16 px cada tile
    pub bounds: WorldBounds,        // (0..20) × (0..11)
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

    /// Converte coordenadas pixel para tile index via floor division (div_euclid) - função associada pois não usa dados de instância
    pub fn pixel_to_tile(px: i32, py: i32) -> Option<(u32, u32)> {
        // Clamp to valid range before conversion to avoid underflow on negative coords
        let max_px = WORLD_WIDTH_TILES as i32 * TILE_SIZE;
        let max_py = WORLD_HEIGHT_TILES as i32 * TILE_SIZE;
        
        Some(((px.max(0).min(max_px) / TILE_SIZE) as u32, (py.max(0).min(max_py) / TILE_SIZE) as u32))
    }

    /// Converte coordenadas de tile para pixel (oposto da conversão acima)
    pub fn tile_to_pixel(tx: u32, ty: u32) -> Option<(i32, i32)> {
        let px = ((tx as u64 * TILE_SIZE as u64).min(1 << 30)) as i32; // safe overflow guard  
        let py = ((ty as u64 * TILE_SIZE as u64).min(1 << 30)) as i32;
        
        Some((px, py))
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
mod tests {
    use super::*;

    #[test]
    fn test_grid_dimensions_20x11() {
        let world = GridWorld::new();
        
        assert_eq!(world.bounds.right_tile, 19); // last tile index (exclusive bound)  
        assert_eq!(world.bounds.bottom_tile, 10); // last tile index (exclusive bound) 
        
        let width = WORLD_WIDTH_TILES as usize;
        let height = WORLD_HEIGHT_TILES as usize;
        
        assert_eq!(world.tiles.len(), width * height);
    }

    #[test]
    fn test_world_bounds_320x176() {
        let world = GridWorld::new();
        
        // World bounds should be (0, 0) to (320, 176) in pixels  
        let pixel_dims = world.pixel_dimensions();
        assert_eq!(pixel_dims.0, WORLD_WIDTH_TILES as i32 * TILE_SIZE); // 320px width
        assert_eq!(pixel_dims.1, WORLD_HEIGHT_TILES as i32 * TILE_SIZE); // 176px height
        
        let pixel_bounds = world.pixel_bounds();
        assert_eq!(pixel_bounds.0, 0); // x start  
        assert_eq!(pixel_bounds.1, 0); // y start
    }

    #[test]
    fn test_determinism_on_reinitialization() {
        let world1 = GridWorld::new();
        let world2 = GridWorld::new();
        
        assert_eq!(world1.tiles.len(), world2.tiles.len());
        for (i, t1) in world1.tiles.iter().enumerate() {
            assert_eq!(*t1, *world2.tiles.get(i).unwrap());
        }
    }

    #[test]
    fn test_pixel_to_tile_rounding_17_23_to_1_1() {
        // Scenario: jogador está na posição pixel (17, 23) dentro do grid  
        let result = GridWorld::pixel_to_tile(17, 23);
        
        assert_eq!(result, Some((1, 1))); // floor division: 17/16=1.06->1, 23/16=1.43->1  
    }

    #[test]
    fn test_pixel_to_tile_edge_cases() {
        // Edge case at tile boundary (exactly on line)  
        assert_eq!(GridWorld::pixel_to_tile(0, 0), Some((0, 0)));
        
        // Position just before next tile edge should still map to current tile  
        let result = GridWorld::pixel_to_tile(TILE_SIZE - 1, TILE_SIZE - 1);
        assert_eq!(result, Some((0, 0))); // floor division: (15/16=0.937->0) for both x and y
        
        // Edge case at boundary (exactly on line)  
        let result = GridWorld::pixel_to_tile(TILE_SIZE, TILE_SIZE);
        assert_eq!(result, Some((1, 1))); // exact division: (16/16=1.0->1) for both x and y
        
        // Edge case at boundary (exactly on line)  
        let result = GridWorld::pixel_to_tile(TILE_SIZE - 1, TILE_SIZE);
        assert_eq!(result, Some((0, 1))); // floor division: (15/16=0.937->0, 16/16=1.0->1)
    }

    #[test]
    fn test_is_within_bounds() {
        let world = GridWorld::new();
        
        // Valid positions within bounds  
        assert!(world.is_within_bounds(0, 0));
        assert!(world.is_within_bounds(TILE_SIZE - 1, TILE_SIZE - 1));
        assert!(world.is_within_bounds(WORLD_WIDTH_TILES as i32 * TILE_SIZE - 1, 
                                       WORLD_HEIGHT_TILES as i32 * TILE_SIZE - 1)); // last pixel
        
        // Invalid positions outside bounds  
        let neg_x = world.is_within_bounds(-1, 0);
        assert!(!neg_x);
        
        let beyond_width = world.is_within_bounds(WORLD_WIDTH_TILES as i32 * TILE_SIZE, 
                                                   WORLD_HEIGHT_TILES as i32 * TILE_SIZE - 1);
        assert!(!beyond_width);
    }

}
