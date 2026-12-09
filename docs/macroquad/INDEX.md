# Macroquad 0.4.14 — Local Knowledge Base Index

Read ONLY the relevant topic file before editing `src/platform/` or `src/main.rs`. Do not guess Macroquad APIs or coordinate values.

- `docs/macroquad/camera.md`: `Camera2D` setup for `320x180`, NDC `zoom` (`2.0 / width`), Y-axis orientation, `set_camera`, `set_default_camera`, and `screen_to_world`.
- `docs/macroquad/camera_follow.md`: Smooth player-following camera clamped to map pixel bounds (prevents showing empty void outside map edges).
- `docs/macroquad/textures.md`: Loading `Texture2D`, enforcing `FilterMode::Nearest`, drawing `16x16` sprites and spritesheet frames (`DrawTextureParams`).
- `docs/macroquad/shapes_ui.md`: Drawing rectangles, lines, pixel text (`draw_text`), health bars, and floating damage numbers.
- `docs/macroquad/combat_fx.md`: Ragnarok-style cast bars, ground AoE target circles/tiles, hit flashes, and custom world cursor markers.
- `docs/macroquad/input_loop.md`: Main loop (`#[macroquad::main]`, `next_frame().await`), `get_frame_time()`, keyboard (`is_key_down` vs `is_key_pressed`), and mouse world coordinates.
- `docs/macroquad/audio.md`: Loading and playing WAV/OGG sound effects (`load_sound`, `play_sound`, `play_sound_once`) and background music loops.
