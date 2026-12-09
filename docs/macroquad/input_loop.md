# Window Config, Main Loop & Input Polling

## Window Configuration (`960x540` Integer Scale)
```rust
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "RPG AI".to_owned(),
        window_width: 960,
        window_height: 540,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        let dt = get_frame_time().min(0.05); // Clamp dt to prevent physics/timer spikes
        clear_background(BLACK);
        // 1. poll input -> Vec<Command>
        // 2. world.tick(dt, &commands) -> Vec<GameEvent>
        // 3. render::draw(&world, &events)
        next_frame().await;
    }
}
```

## Keyboard & Mouse Polling (`src/platform/input.rs`)
- **`is_key_down(KeyCode)`**: Continuous state while held (use for movement: `W/A/S/D`, `Up/Down/Left/Right`).
- **`is_key_pressed(KeyCode)`**: Fires once on key-down frame (use for discrete actions: attack, skills, interact).
- **`is_mouse_button_pressed(MouseButton)`**: Fires once on click (`MouseButton::Left`, `MouseButton::Right`).

```rust
let mut dir = Vec2::ZERO;
if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { dir.y -= 1.0; }
if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { dir.y += 1.0; }
if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { dir.x -= 1.0; }
if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { dir.x += 1.0; }
if dir.length_squared() > 0.0 {
    dir = dir.normalize();
}
```
