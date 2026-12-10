# Action RPG & Ragnarok-Style Combat Visuals (`320x180`)

## Cast Bar Above Entity (Skill Casting Progress)
Draw a thin progress bar above the caster's head (`progress` in `0.0..=1.0`).

```rust
use macroquad::prelude::*;

pub fn draw_cast_bar(entity_x: f32, entity_y: f32, progress: f32) {
    let ratio = progress.clamp(0.0, 1.0);
    let width = 18.0;
    let height = 2.0;
    let bar_x = entity_x - 1.0;
    let bar_y = entity_y - 7.0;

    draw_rectangle(bar_x, bar_y, width, height, Color::from_rgba(20, 20, 30, 220));
    draw_rectangle(bar_x, bar_y, width * ratio, height, SKYBLUE);
}
```

## Ground AoE Indicator & Tile Highlight (Target Selection)
Use `Color::from_rgba(r, g, b, alpha)` for semi-transparent ground skill zones (e.g., `alpha = 70`).

```rust
// Circular AoE preview at world mouse position
pub fn draw_aoe_circle(center_x: f32, center_y: f32, radius_px: f32) {
    draw_circle(center_x, center_y, radius_px, Color::from_rgba(80, 180, 255, 60));
    draw_circle_lines(center_x, center_y, radius_px, 1.0, SKYBLUE);
}

// Highlight hovered 16x16 grid tile (snap world_mouse to 16px grid)
pub fn draw_tile_cursor(world_mouse: Vec2) {
    let tile_x = (world_mouse.x / 16.0).floor() * 16.0;
    let tile_y = (world_mouse.y / 16.0).floor() * 16.0;
    draw_rectangle_lines(tile_x, tile_y, 16.0, 16.0, 1.0, YELLOW);
}
```

## Hit Flash Tint on Sprites
When an entity takes damage (`hit_flash_timer > 0.0`), pass `RED` or a bright tint as the `color` parameter to `draw_texture` / `draw_texture_ex`:

```rust
let tint = if is_flashing { RED } else { WHITE };
draw_texture(&texture, x, y, tint);
```
