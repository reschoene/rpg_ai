use crate::core::grid::coords;


pub const TILE_SIZE: i32 = coords::TILE_SIZE;
pub const WORLD_WIDTH_TILES: u32 = coords::WORLD_WIDTH_TILES;
pub const WORLD_HEIGHT_TILES: u32 = coords::WORLD_HEIGHT_TILES;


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
            right_tile: WORLD_WIDTH_TILES - 1,
            top_tile: 0,
            bottom_tile: WORLD_HEIGHT_TILES - 1,
        }
    }

    pub fn contains(&self, x: u32, y: u32) -> bool {
        x <= self.right_tile && y <= self.bottom_tile
    }

    pub fn pixel_dimensions(&self) -> (i32, i32) {
        let w = WORLD_WIDTH_TILES as i32 * TILE_SIZE;
        let h = WORLD_HEIGHT_TILES as i32 * TILE_SIZE;
        (w, h)
    }

    pub fn pixel_bounds(&self) -> (i32, i32, i32, i32) {
        let w = WORLD_WIDTH_TILES as i32 * TILE_SIZE;
        let h = WORLD_HEIGHT_TILES as i32 * TILE_SIZE;
        (0, 0, w, h)
    }

    pub fn tile_count(&self) -> usize {
        WORLD_WIDTH_TILES as usize * WORLD_HEIGHT_TILES as usize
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
pub struct GridWorld {
    pub tiles: Vec<Tile>,
    pub bounds: WorldBounds,
}

impl Default for GridWorld {
    fn default() -> Self {
        Self::new()
    }
}

/// Cria novo mundo grid com tiles vazios e world bounds fixos para viewport 320x180
impl GridWorld {
    pub fn new() -> Self {
        let width = WORLD_WIDTH_TILES as usize;
        let height = WORLD_HEIGHT_TILES as usize;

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

    pub fn with_layout(layout_fn: impl FnOnce(&mut [Tile])) -> Self {
        let mut world = GridWorld::new();

        layout_fn(world.tiles.as_mut_slice());

        world
    }

    pub fn get_tile(&self, x: u32, y: u32) -> Option<&Tile> {
        if x <= self.bounds.right_tile && y <= self.bounds.bottom_tile {
            Some(&self.tiles[y as usize * WORLD_WIDTH_TILES as usize + x as usize])
        } else {
            None
        }
    }

    pub fn get_tile_mut(&mut self, x: u32, y: u32) -> Option<&mut Tile> {
        if x <= self.bounds.right_tile && y <= self.bounds.bottom_tile {
            Some(&mut self.tiles[y as usize * WORLD_WIDTH_TILES as usize + x as usize])
        } else {
            None
        }
    }

    pub fn is_solid_at(&self, x: u32, y: u32) -> bool {
        self.get_tile(x, y).map(|t| t.is_wall).unwrap_or(false)
    }

    pub fn is_within_bounds(&self, px: i32, py: i32) -> bool {
        (0..320).contains(&px) && (0..176).contains(&py)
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


