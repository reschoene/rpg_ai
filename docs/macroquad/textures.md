# Textures & Pixel Art Sprites (`16x16`)

## Loading Textures (Strict Nearest Neighbor)
Always apply `FilterMode::Nearest` immediately after loading any texture so `16x16` pixel art stays crisp when scaled to `960x540`.

```rust
use macroquad::prelude::*;

pub async fn load_pixel_texture(path: &str) -> Result<Texture2D, macroquad::Error> {
    let texture = load_texture(path).await?;
    texture.set_filter(FilterMode::Nearest);
    Ok(texture)
}
```

## Drawing Full Texture vs. Spritesheet Tile (`16x16`)
```rust
// Draw entire texture at world position (x, y)
draw_texture(&texture, x, y, WHITE);

// Draw a specific 16x16 frame from a spritesheet (e.g., column `col`, row `row`)
pub fn draw_tile(texture: &Texture2D, world_x: f32, world_y: f32, col: u32, row: u32, flip_x: bool) {
    let tile_size = 16.0;
    draw_texture_ex(
        texture,
        world_x,
        world_y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(tile_size, tile_size)),
            source: Some(Rect::new(
                col as f32 * tile_size,
                row as f32 * tile_size,
                tile_size,
                tile_size,
            )),
            flip_x,
            ..Default::default()
        },
    );
}
```
