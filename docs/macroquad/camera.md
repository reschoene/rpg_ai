# Camera2D & Virtual Resolution (`320x180`)

## Core Coordinate Rules (NDC Zoom)
Macroquad's `Camera2D::zoom` uses **Normalized Device Coordinates (NDC)** ranging from `-1.0` to `1.0` (total span = `2.0`).
- **Formula:** `zoom = vec2(2.0 / virtual_width, 2.0 / virtual_height)`
- For `320x180`, `zoom` MUST be `vec2(2.0 / 320.0, 2.0 / 180.0)` (`0.00625` and `0.01111`).
- **NEVER** pass large numbers like `1.0`, `10.0`, or `320.0` to `zoom` — values `>= 1.0` zoom into 1 pixel or less, making sprites giant or off-screen.
- **FORBIDDEN:** Do NOT use `Camera2D::from_display_rect(...)` because it sets negative Y zoom (`-2.0 / h`) and flips the Y-axis upside down.

## Standard 2D Top-Down Camera Setup
```rust
use macroquad::prelude::*;

pub const VIRTUAL_WIDTH: f32 = 320.0;
pub const VIRTUAL_HEIGHT: f32 = 180.0;

pub fn create_world_camera(target_pos: Vec2) -> Camera2D {
    Camera2D {
        target: target_pos, // Center of view in world pixels (e.g., vec2(160.0, 90.0))
        zoom: vec2(2.0 / VIRTUAL_WIDTH, 2.0 / VIRTUAL_HEIGHT),
        ..Default::default()
    }
}
```

## Render Pass & Screen-to-World Conversion
```rust
// 1. Activate world camera before drawing map/entities
let cam = create_world_camera(vec2(160.0, 90.0));
set_camera(&cam);
// ... draw tiles, player, enemies, world popups ...

// 2. Reset to default screen camera if drawing fixed screen-space HUD
set_default_camera();

// 3. Convert mouse screen position to 320x180 world coordinates
let (mx, my) = mouse_position();
let world_mouse: Vec2 = cam.screen_to_world(vec2(mx, my));
```
