use crate::core::grid::coords;


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBounds {
    pub left_tile: u32,
    pub right_tile: u32,
    pub top_tile: u32,
    pub bottom_tile: u32,
}

impl WorldBounds {
    pub fn new() -> Self {
        WorldBounds {
            left_tile: 0,
            right_tile: coords::WORLD_WIDTH_TILES - 1,
            top_tile: 0,
            bottom_tile: coords::WORLD_HEIGHT_TILES - 1,
        }
    }

    pub fn contains(&self, x: u32, y: u32) -> bool {
        x <= self.right_tile && y <= self.bottom_tile
    }

    pub fn pixel_dimensions(&self) -> (i32, i32) {
        let w = coords::MAX_WORLD_WIDTH;
        let h = coords::MAX_WORLD_HEIGHT;
        (w, h)
    }

    pub fn pixel_bounds(&self) -> (i32, i32, i32, i32) {
        let w = coords::MAX_WORLD_WIDTH;
        let h = coords::MAX_WORLD_HEIGHT;
        (0, 0, w, h)
    }

    pub fn tile_count(&self) -> usize {
        coords::WORLD_WIDTH_TILES as usize * coords::WORLD_HEIGHT_TILES as usize
    }

}


impl Default for WorldBounds {
    fn default() -> Self {
        Self::new()
    }
}



#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tile {
    pub id: u32,
    pub is_wall: bool,
    pub sprite_index: Option<u8>,
}


#[derive(Debug, Clone)]
pub struct TileGrid {
    pub tiles: Vec<Tile>,
    pub bounds: WorldBounds,
}

impl Default for TileGrid {
    fn default() -> Self {
        Self::new()
    }
}

/// Cria novo mundo grid com tiles vazios e world bounds fixos para viewport 480x270 (30×16 tiles = 480×256 px)
impl TileGrid {
    pub fn new() -> Self {
        let width = coords::WORLD_WIDTH_TILES as usize;
        let height = coords::WORLD_HEIGHT_TILES as usize;

        let mut tiles = Vec::with_capacity(width * height);

        for _ in 0..height {
            for _ in 0..width {
                tiles.push(Tile::default());
            }
        }

        TileGrid {
            tiles,
            bounds: WorldBounds::new(),
        }
    }

    pub fn with_layout(layout_fn: impl FnOnce(&mut [Tile])) -> Self {
        let mut world = TileGrid::new();

        layout_fn(world.tiles.as_mut_slice());

        world
    }

    /// Obtém índice linear do tile em (x, y) - usado internamente por get_tile*()
    fn tile_index(x: usize, y: usize) -> usize {
        let stride = coords::WORLD_WIDTH_TILES as usize;
        y * stride + x
    }

    pub fn get_tile(&self, x: u32, y: u32) -> Option<&Tile> {
        if x <= self.bounds.right_tile && y <= self.bounds.bottom_tile {
            Some(&self.tiles[Self::tile_index(x as usize, y as usize)])
        } else {
            None
        }
    }

    pub fn get_tile_mut(&mut self, x: u32, y: u32) -> Option<&mut Tile> {
        if x <= self.bounds.right_tile && y <= self.bounds.bottom_tile {
            Some(&mut self.tiles[Self::tile_index(x as usize, y as usize)])
        } else {
            None
        }
    }

    pub fn is_solid_at(&self, x: u32, y: u32) -> bool {
        self.get_tile(x, y).map(|t| t.is_wall).unwrap_or(false)
    }

    pub fn is_within_bounds(&self, px: i32, py: i32) -> bool {
        (0..480).contains(&px) && (0..256).contains(&py)
    }

    pub fn pixel_dimensions(&self) -> (i32, i32) {
        self.bounds.pixel_dimensions()
    }

    pub fn pixel_bounds(&self) -> (i32, i32, i32, i32) {
        self.bounds.pixel_bounds()
    }

}


#[cfg(test)]
#[path = "world_tests.rs"]
mod world_tests;
