# Tasks: realtime-shell-refactor

## 1. Dependencies & Pure Core Types (Zero Macroquad)

- [ ] 1.1 Adicionar `rand = "0.8"` e `rand_chacha = "0.3"` em `[dependencies]` no `Cargo.toml` e verificar `cargo check`
- [ ] 1.2 Criar `src/core/command.rs` com `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Command { MoveNorth, MoveSouth, MoveWest, MoveEast }`
- [ ] 1.3 Criar `src/core/event.rs` com `#[derive(Debug, Clone, PartialEq)] pub enum GameEvent { PlayerMoved { x: i32, y: i32 }, MovementBlocked }`
- [ ] 1.4 Criar `src/core/rng.rs` com `SeededRng(ChaCha8Rng)` (`from_seed(seed: u64)` e método auxiliar determinístico como `next_u32()` ou `chance(percent: u8) -> bool`) e seus testes unitários em `src/core/rng_tests.rs`
- [ ] 1.5 Exportar `command`, `event` e `rng` em `src/core/mod.rs` e rodar `cargo clippy --all-targets -- -D warnings && cargo test`

## 2. Core WorldState & Continuous Simulation (`src/core/world.rs`)

- [ ] 2.1 Ler `src/state.rs` e `src/core/grid/` apenas o necessário para mapear os campos e chamadas atuais de movimentação/colisão (sem alterar `src/core/grid/collision.rs`)
- [ ] 2.2 Criar `src/core/world.rs` (< 200 linhas) definindo `WorldState` (com `grid`, `player`, `rng: SeededRng`, `elapsed_time: f32`), construtores `new()` e `with_seed(seed: u64)`, e `pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent>` preservando exatamente a lógica existente de movimentação e colisão
- [ ] 2.3 Criar `src/core/world_tests.rs` (< 250 linhas) migrando todos os casos de teste de `src/state_tests.rs` para `WorldState::with_seed(...)` + `world.tick(...)` (passando `&[Command::...]` diretamente, sem chamar funções de input) e adicionando testes para `elapsed_time` e eventos `PlayerMoved`/`MovementBlocked`
- [ ] 2.4 Exportar `pub mod world;` em `src/core/mod.rs` e rodar `cargo clippy --all-targets -- -D warnings && cargo test`

## 3. Imperative Shell (`src/platform/`)

- [ ] 3.1 Criar `src/platform/camera.rs` (~30 linhas) configurando a câmera 2D `320x180` sem `Camera2D::from_display_rect`
- [ ] 3.2 Criar `src/platform/input.rs` (~50 linhas) com `pub fn poll_commands() -> Vec<Command>` lendo teclado (`W/Up`, `S/Down`, `A/Left`, `D/Right`) via `macroquad` sem mutar `WorldState`
- [ ] 3.3 Criar `src/platform/render.rs` (~80 linhas) migrando o desenho de `src/render/world.rs` para `pub fn draw_world(world: &WorldState, _events: &[GameEvent])` (recebendo `&WorldState` imutável e zero leitura de teclado)
- [ ] 3.4 Criar `src/platform/mod.rs` exportando `camera`, `input` e `render`, e atualizar `src/lib.rs` para exportar `pub mod platform;` (removendo `pub mod render;`)

## 4. Main Loop Orchestration & Cleanup

- [ ] 4.1 Atualizar `src/main.rs` (~40 linhas) para instanciar `WorldState::new()` e executar o loop `let commands = platform::input::poll_commands(); let events = world.tick(get_frame_time(), &commands); platform::render::draw_world(&world, &events);`
- [ ] 4.2 Deletar os arquivos legados `src/state.rs`, `src/state_tests.rs` e o diretório `src/render/`
- [ ] 4.3 Verificar que nenhum arquivo fora de `src/platform/` e `src/main.rs` importa `macroquad`, e que todos os arquivos de produção têm < 200 linhas e teste irmão < 250 linhas

## 5. Final Verification & Coverage Gate

- [ ] 5.1 Rodar `cargo clippy --all-targets -- -D warnings && cargo test` e confirmar 0 warnings e 100% dos testes passando
- [ ] 5.2 Rodar `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only` e confirmar cobertura de linhas >= 90% em `src/core/` e `src/data/`
- [ ] 5.3 Rodar `timeout 5s cargo run` (ou checar build binário) para validar inicialização limpa sem erros de runtime
