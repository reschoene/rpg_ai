# Tasks: Grid Movement System Implementation

## 1. World Grid Structure (`src/core/grid/world.rs` & `mod.rs`)

- [x] 1.1 Criar `src/core/grid/mod.rs` e `src/core/grid/world.rs` com constantes (`TILE_SIZE = 16`, `WORLD_WIDTH_TILES = 20`, `WORLD_HEIGHT_TILES = 11`), `WorldBounds`, `pub struct Tile` e `pub struct GridWorld` (com conversão `pixel_to_tile` via `div_euclid`).
- [x] 1.2 Criar testes unitários (`#[cfg(test)]`) em `src/core/grid/world.rs` validando dimensões `20x11`, limites `(0,0)..(320,176)`, determinismo na reinicialização e arredondamento de pixels `(17, 23) -> (1, 1)`.
- [x] 1.3 Validar Grupo 1 com `cargo clippy --all-targets -- -D warnings && cargo test`.

## 2. Collision Detection Logic (`src/core/grid/collision.rs`)

- [x] 2.1 Criar `src/core/grid/collision.rs` com `pub enum Direction` (`North`, `South`, `West`, `East`), `pub struct Player` (`x: i32, y: i32, direction: Direction`) e movimentação ortogonal de 16px bloqueando diagonais, paredes e limites do mapa.
- [x] 2.2 Criar testes unitários (`#[cfg(test)]`) em `src/core/grid/collision.rs` cobrindo movimento válido nas 4 direções, bloqueio de diagonal, colisão com parede, bloqueio nas bordas (ex: coluna 0 à esquerda) e liberação após parede deixar de ser sólida.
- [x] 2.3 Validar Grupo 2 com `cargo clippy --all-targets -- -D warnings && cargo test`.

## 3. Data & Rendering Layer (`assets/data/tiles.json` & `src/render/world.rs`)

- [x] 3.1 Criar `assets/data/tiles.json` com definições básicas de tiles (`floor`, `wall`, `empty`) e loader em `src/data/tiles.rs` usando `serde` + `serde_json` (com testes unitários de desserialização).
- [x] 3.2 Criar `src/render/world.rs` com `pub fn draw_world(world: &GridWorld, player: &Player)` usando `Camera2D` (`320x180`, `FilterMode::Nearest`), retângulos placeholder e leitura de input (`WASD`/Setas).
- [x] 3.3 Validar Grupo 3 com `cargo clippy --all-targets -- -D warnings && cargo test`.

## 4. Integration & Final Validation (`src/state.rs` & `src/main.rs`)

- [x] 4.1 Criar `src/state.rs` conectando `GridWorld` e `Player`, e atualizar `src/main.rs` para inicializar o mundo, processar input por frame e chamar `draw_world(&state.world, &state.player)`.
- [x] 4.2 Validar todo o projeto com `cargo clippy --all-targets -- -D warnings && cargo test` e testar abertura da janela com `timeout 5s cargo run`.

### Completed This Session (Task Group 4)
- ✓ Task 4.1: Created state module connecting GridWorld and Player, updated main.rs with world initialization, input processing per frame, and draw_world call
- ✓ Task 4.2: Validated entire project - all tests pass (11/11), clippy clean

All tracked tasks are complete. Review or verify the change as appropriate before archiving.