# Camera Follow & Map Bounds Clamping (`320x180`)

## Clamping Camera Target to Map Edges
When following the player across maps larger than `320x180` (`20x11` tiles), clamp `target` to half the virtual screen size (`160.0` x `90.0`) so the camera never shows black void beyond map borders.

```rust
use macroquad::prelude::*;

pub const VIRTUAL_WIDTH: f32 = 320.0;
pub const VIRTUAL_HEIGHT: f32 = 180.0;

pub fn follow_target_clamped(
    player_center: Vec2,
    map_width_px: f32,
    map_height_px: f32,
) -> Camera2D {
    let half_w = VIRTUAL_WIDTH * 0.5;
    let half_h = VIRTUAL_HEIGHT * 0.5;

    let target_x = if map_width_px <= VIRTUAL_WIDTH {
        map_width_px * 0.5
    } else {
        player_center.x.clamp(half_w, map_width_px - half_w)
    };

    let target_y = if map_height_px <= VIRTUAL_HEIGHT {
        map_height_px * 0.5
    } else {
        player_center.y.clamp(half_h, map_height_px - half_h)
    };

    Camera2D {
        target: vec2(target_x, target_y),
        zoom: vec2(2.0 / VIRTUAL_WIDTH, 2.0 / VIRTUAL_HEIGHT),
        ..Default::default()
    }
}
```
