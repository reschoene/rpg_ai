use crate::core::grid::coords;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBounds {
    pub left_tile: u32,
    pub right_tile: u32,
    pub top_tile: u32,
    pub bottom_tile: u32,
}

impl WorldBounds {
    pub fn new(width_tiles: u32, height_tiles: u32) -> Self {
        let stride = width_tiles as usize;
        WorldBounds {
            left_tile: 0,
            right_tile: (stride as u32) - 1,
            top_tile: 0,
            bottom_tile: height_tiles - 1,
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
        (self.right_tile as usize + 1) * (self.bottom_tile as usize + 1)
    }

}

impl Default for WorldBounds {
    fn default() -> Self {
        let width = coords::WORLD_WIDTH_TILES as usize;
        let height = coords::WORLD_HEIGHT_TILES as usize;
        Self::new(width as u32, height as u32)
    }
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    pub id: u32,
    pub is_wall: bool,
    pub sprite_index: Option<u8>,
}

impl Default for Tile {
    fn default() -> Self {
        Self::new(0, None)
    }
}

impl Tile {
    pub fn new(id: u32, sprite_index: Option<u8>) -> Self {
        let tile_id = id % 2u32;
        Tile {
            id,
            is_wall: tile_id == 1u32,
            sprite_index,
        }
    }

    pub fn with_sprite(id: u32, sprite_index: Option<u8>) -> Self {
        let tile_id = id % 2u32;
        Tile {
            id,
            is_wall: tile_id == 1u32,
            sprite_index,
        }
    }

    pub fn empty() -> Self {
        Self::new(0, None)
    }

}


#[derive(Debug, Clone)]
pub struct TileGrid {
    pub width_tiles: usize,
    pub height_tiles: usize,
    pub tiles: Vec<Tile>,
    pub bounds: WorldBounds,
}

impl Default for TileGrid {
    fn default() -> Self {
        Self::new(coords::WORLD_WIDTH_TILES, coords::WORLD_HEIGHT_TILES)
    }
}


/// Cria novo mundo grid com tiles vazios e world bounds dinâmicos.
impl TileGrid {
    pub fn new(width_tiles: u32, height_tiles: u32) -> Self {
        let width = width_tiles as usize;
        let height = height_tiles as usize;

        let mut tiles = Vec::with_capacity(width * height);

        for _ in 0..height {
            for _ in 0..width {
                tiles.push(Tile::empty());
            }
        }

        TileGrid {
            width_tiles: width,
            height_tiles: height,
            tiles,
            bounds: WorldBounds::new(width as u32, height as u32),
        }
    }

    pub fn with_layout(layout_fn: impl FnOnce(&mut [Tile])) -> Self {
        let mut world = TileGrid::default();

        layout_fn(world.tiles.as_mut_slice());

        world
    }

    pub fn get_tile(&self, x: u32, y: u32) -> Option<&Tile> {
        if self.bounds.contains(x, y) {
            let idx = (y as usize) * self.width_tiles + (x as usize);
            Some(&self.tiles[idx])
        } else {
            None
        }
    }

    pub fn get_tile_mut(&mut self, x: u32, y: u32) -> Option<&mut Tile> {
        if self.bounds.contains(x, y) {
            let idx = (y as usize) * self.width_tiles + (x as usize);
            Some(&mut self.tiles[idx])
        } else {
            None
        }
    }

    pub fn is_solid_at(&self, x: u32, y: u32) -> bool {
        self.get_tile(x, y).map(|t| t.is_wall).unwrap_or(false)
    }

    pub fn is_within_bounds(&self, px: i32, py: i32) -> bool {
        let right_px = self.width_tiles as i32 * coords::TILE_SIZE;
        let bottom_px = self.height_tiles as i32 * coords::TILE_SIZE;
        (0..right_px).contains(&px) && (0..bottom_px).contains(&py)
    }

    pub fn pixel_dimensions(&self) -> (i32, i32) {
        self.bounds.pixel_dimensions()
    }

    pub fn pixel_bounds(&self) -> (i32, i32, i32, i32) {
        self.bounds.pixel_bounds()
    }

}


#[cfg(test)] #[allow(clippy::unwrap_used)] #[allow(clippy::expect_used)]
#[path = "world_tests.rs"]
mod world_tests;
