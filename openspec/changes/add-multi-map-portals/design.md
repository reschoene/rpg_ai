# Design: Multi-Map Portals Implementation Plan

## Architecture Overview

```text
┌─────────────────────────────────────────────────────────────┐
│                    MULTI-MAP NAVIGATION                       │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  [main.rs (Shell)] ──reads──▶ assets/data/maps.json           │
│         │                     assets/data/maps/map_*.json     │
│         ▼                                                     │
│  [data/map.rs] ──parses──▶ MapDataWithPortals + MapIndex      │
│         │                                                     │
│         ▼                                                     │
│  [core/world.rs + core/portal.rs (Pure Core)]                 │
│    ├── PortalSystem (AABB overlap + spatial can_trigger)      │
│    ├── FadeState (Idle -> FadingOut 0.2s -> FadingIn 0.2s)    │
│    └── Emits GameEvent::PortalTriggered once at alpha == 1.0  │
│         │                                                     │
│         ▼                                                     │
│  [platform/render.rs] ──draws──▶ Fade black rect + Error text │
└─────────────────────────────────────────────────────────────┘
```

---

## Module Contracts & Signatures

### 1. Core Module: `src/core/portal.rs` (< 180 lines, zero I/O)

Encapsulates portal coordinates, spatial anti-loop flag (`can_trigger`), and the 0.2s fade-out / 0.2s fade-in state machine.

```rust
use super::grid::{collision::Rect, coords::TILE_SIZE};

pub const FADE_DURATION: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portal {
    pub x: i32,
    pub y: i32,
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FadeState {
    Idle,
    FadingOut,
    FadingIn,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingPortal {
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone)]
pub struct PortalSystem {
    pub portals: Vec<Portal>,
    pub can_trigger: bool,
    pub fade_state: FadeState,
    pub fade_alpha: f32,
    pub pending: Option<PendingPortal>,
}

impl PortalSystem {
    pub fn new(portals: Vec<Portal>) -> Self;
    pub fn start_fade_in(&mut self);
    pub fn cancel_transition(&mut self);
    pub fn is_blocking_movement(&self) -> bool;
    pub fn tick(&mut self, dt: f32, player_hitbox: Rect) -> Option<PendingPortal>;
}
```

**State Machine Behavior:**
- `new(portals)`: Initializes `can_trigger = false`, `fade_state = FadeState::Idle`, `fade_alpha = 0.0`, `pending = None`.
- `start_fade_in()`: Sets `can_trigger = false`, `fade_state = FadeState::FadingIn`, `fade_alpha = 1.0`, `pending = None`.
- `cancel_transition()`: Resets `fade_state = FadeState::Idle`, `fade_alpha = 0.0`, `pending = None`, `can_trigger = false`.
- `is_blocking_movement()`: Returns `self.fade_state != FadeState::Idle`.
- `tick(dt, player_hitbox)`:
  - `FadeState::FadingOut`: Advances `fade_alpha = (fade_alpha + dt / FADE_DURATION).min(1.0)`. On the tick `fade_alpha >= 1.0`, takes and returns `self.pending.take()` once while keeping `fade_alpha = 1.0` until `apply_map_transition` or `cancel_transition` is called.
  - `FadeState::FadingIn`: Decreases `fade_alpha = (fade_alpha - dt / FADE_DURATION).max(0.0)`. When `fade_alpha <= 0.0`, transitions to `FadeState::Idle`. Returns `None`.
  - `FadeState::Idle`: Checks AABB overlap (`a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y`) between `player_hitbox` and each portal rect `(portal.x as f32 * TILE_SIZE, portal.y as f32 * TILE_SIZE, TILE_SIZE, TILE_SIZE)`.
    - No overlap: sets `self.can_trigger = true`, returns `None`.
    - Overlap and `self.can_trigger`: sets `self.can_trigger = false`, `self.fade_state = FadeState::FadingOut`, `self.fade_alpha = 0.0`, stores `self.pending = Some(PendingPortal { target_map_id, target_x, target_y })`, returns `None`.

---

### 2. Data Module: `src/data/map.rs` (< 190 lines)

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
pub struct PortalData {
    pub x: i32,
    pub y: i32,
    pub target_map_id: u8,
    pub target_x: i32,
    pub target_y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapDataWithPortals {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub spawn: SpawnPoint,
    pub grid: Vec<u8>,
    pub portals: Vec<PortalData>,
}

pub fn parse_map_with_portals(raw: &str) -> Result<MapDataWithPortals, String>;
pub fn parse_map_index(raw: &str) -> Result<HashMap<u8, String>, String>;
```

**Validation Rules:**
- `parse_map_with_portals`: Validates `0 <= x < width as i32`, `0 <= y < height as i32`, `target_x >= 0`, `target_y >= 0`, and walkable tile at `(x, y)` (`matches!(tile_id, 0 | 1 | 6 | 8)`).
- `parse_map_index`: Deserializes `HashMap<String, String>` from `assets/data/maps.json`, parses keys as `u8`, and rejects empty paths.

---

### 3. Core Event & World Split: `event.rs`, `world.rs`, `world/tick_logic.rs`

- `src/core/event.rs`:

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    PortalTriggered {
        target_map_id: u8,
        target_x: i32,
        target_y: i32,
    },
}
```

- `src/core/world.rs` (< 160 lines, zero `std::fs`) + `src/core/world/tick_logic.rs` (< 120 lines):

```rust
impl WorldState {
    pub fn from_map_data_with_portals(data: MapDataWithPortals, seed: u64) -> Result<Self, String>;
    pub fn apply_map_transition(
        &mut self,
        data: MapDataWithPortals,
        target_x: i32,
        target_y: i32,
    ) -> Result<(), String>;
    pub fn set_error_popup(&mut self, msg: String);
}
```

- **Execution Order inside `tick(dt, commands)` (`tick_logic.rs`):**
  1. Decrement `error_popup` timer by `dt`; set to `None` when `<= 0.0`.
  2. Call `self.portal_system.tick(dt, self.player.hitbox())`. If `Some(pending)` is returned, push `GameEvent::PortalTriggered { target_map_id: pending.target_map_id, target_x: pending.target_x, target_y: pending.target_y }`.
  3. If `self.portal_system.is_blocking_movement()`, skip player movement/action commands for this tick.

---

### 4. Platform Render & Entrypoint: `src/platform/render.rs` & `src/main.rs`

- `src/platform/render.rs` (< 130 lines):

```rust
pub fn draw(world: &WorldState, sprites: &mut SpriteAtlas);
```

  - Draws world and player as usual.
  - If `world.portal_system.fade_alpha > 0.0`, draws screen-space black rectangle with alpha `(world.portal_system.fade_alpha * 255.0) as u8`.
  - If `let Some((ref msg, _)) = world.error_popup`, draws red status banner on screen.

- `src/main.rs` (< 100 lines):
  - Loads `assets/data/maps.json` via `std::fs::read_to_string` + `parse_map_index`.
  - Resolves ID `0`, loads `assets/data/maps/map_0_village.json`, parses via `parse_map_with_portals`, and creates `WorldState`.
  - Iterates events returned by `world.tick(dt, &commands)`: on `GameEvent::PortalTriggered { target_map_id, target_x, target_y }`, resolves path from `map_index`, reads and parses target map JSON, and calls `world.apply_map_transition(data, target_x, target_y)`. On any `Err(e)`, calls `world.set_error_popup(e)`.

---

## Test Coverage Plan (>= 90% in `core/` and `data/`)

- `src/core/portal_tests.rs`: `FadeState` cycle (`Idle -> FadingOut -> FadingIn -> Idle`), single-emission at `alpha == 1.0`, spatial anti-loop (`can_trigger` stays `false` until player leaves portal rect), and `is_blocking_movement()`.
- `src/data/map_tests.rs`: `parse_map_with_portals` (valid, out-of-bounds, wall tile) and `parse_map_index` (valid, invalid key).
- `src/core/world_tests.rs`: `WorldState::tick()` emitting `PortalTriggered`, `apply_map_transition` placing player at `(target_x, target_y)`, and `set_error_popup` cancelling active fade.
