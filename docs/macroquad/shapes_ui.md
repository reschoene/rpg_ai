# Shapes, Pixel Text & In-World UI (`320x180`)

## Rectangles & Outlines (Placeholders & Hitboxes)
Coordinates `(x, y)` represent the **top-left corner** in world pixels (`0.0..320.0`, `0.0..180.0`).

```rust
use macroquad::prelude::*;

// Solid rectangle (e.g., 16x16 tile or entity placeholder)
draw_rectangle(x, y, 16.0, 16.0, BLUE);

// 1px border outline
draw_rectangle_lines(x, y, 16.0, 16.0, 1.0, WHITE);
```

## Health Bars & Floating Damage Numbers
In `320x180` virtual space, keep font sizes small (`8.0` to `16.0`). Note that `draw_text` uses `(x, y)` as the **bottom-left baseline** of the text.

```rust
// Mini HP bar above a 16x16 entity
pub fn draw_health_bar(x: f32, y: f32, current_hp: f32, max_hp: f32) {
    let ratio = (current_hp / max_hp.max(1.0)).clamp(0.0, 1.0);
    let width = 16.0;
    let height = 2.0;
    draw_rectangle(x, y - 4.0, width, height, DARKGRAY);
    draw_rectangle(x, y - 4.0, width * ratio, height, RED);
}

// Floating damage popup
pub fn draw_damage_text(x: f32, y: f32, amount: u32, is_crit: bool) {
    let label = amount.to_string();
    let color = if is_crit { YELLOW } else { WHITE };
    draw_text(&label, x, y, 10.0, color);
}
```
