# Tasks

## 1. Criar invariâncias de estado e testes unitários

- [x] 1.1 Criar `src/core/world/invariants.rs` com `WorldInvariant` enum (`PlayerInBounds`, `PortalInBounds`, `TimeNonNegative`, `FadeBlockingConsistent`, `PortalAntiLoopSafe`), struct `InvariantViolation { pub kind: WorldInvariant, pub detail: String }`, e `pub fn check_invariants(world: &WorldState) -> Vec<InvariantViolation>`. Validar com `cargo clippy --all-targets -- -D warnings`.
- [x] 1.2 Adicionar `pub fn check_invariants(&self) -> Vec<InvariantViolation>` em `src/core/world.rs` delegando para `invariants::check_invariants(self)`. Validar com `cargo clippy --all-targets -- -D warnings`.
- [x] 1.3 Criar `src/core/world/invariants_tests.rs` (linkado via `#[cfg(test)] #[path = "invariants_tests.rs"] mod invariants_tests;`) testando todas as 5 invariâncias com asserções explícitas. Validar com `cargo clippy --all-targets -- -D warnings && cargo test`.

## 2. Configurar feature gate dev-tools e estrutura do binário

- [x] 2.1 Adicionar `[features] dev-tools = []` e `[[bin]] name = "simulate" path = "src/bin/simulate/mod.rs" required-features = ["dev-tools"]` em `Cargo.toml`. Validar com `cargo build --release`.
- [x] 2.2 Criar `src/bin/simulate/dto.rs` com `SimulateScenario` (`seed: u64`, `initial_map_id: u8`, `player_pos: Option<[f32; 2]>`, `max_frames: u32`, `dt: f32`, `inputs: Vec<InputBatch>`), `InputBatch` (`start_frame: u32`, `end_frame: u32`, `commands: Vec<String>`) e `FrameSnapshot` (`frame: u32`, `elapsed_time: f32`, `map_id: u8`, `player_pos: [f32; 2]`, `player_dir: String`, `portal_blocking: bool`, `events: Vec<String>`, `violations: Vec<String>`), derivando `Serialize`/`Deserialize`.

## 3. Implementar rastreador de bounce loop e executor de simulação

- [x] 3.1 Criar `src/bin/simulate/tracker.rs` com `MapTransitionTracker` (`transition_frames: Vec<u32>`, `window_frames: u32`), `new(window_frames: u32) -> Self` e `record_and_check(&mut self, frame: u32) -> Option<String>` que detecta >= 2 transições dentro de `window_frames` (ex: 5 frames). Validar com `cargo clippy --all-targets -- -D warnings`.
- [x] 3.2 Criar `src/bin/simulate/runner.rs` com `run_simulation(scenario: &SimulateScenario, map_index: &HashMap<u8, String>) -> Result<Vec<FrameSnapshot>, String>` replicando o loop de `src/main.rs` (instancia `WorldState`, aplica `SeededRng::from_seed(scenario.seed)`, alimenta `Command`s por frame, trata `GameEvent::PortalTriggered` com `apply_map_transition`, valida `world.check_invariants()` e `tracker.record_and_check(frame)`). Validar com `cargo clippy --all-targets -- -D warnings`.

## 4. Implementar entrypoint CLI e testes do simulador

- [x] 4.1 Criar `src/bin/simulate.rs` declarando `mod dto; mod runner; mod tracker;`, lendo o caminho do cenário JSON via `std::env::args()`, executando `runner::run_simulation` e imprimindo uma linha JSON (`serde_json::to_string`) por `FrameSnapshot` no stdout. Validar com `cargo build --features dev-tools --bin simulate`.
- [x] 4.2 Criar `src/bin/simulate/runner_tests.rs` testando determinismo por seed, detecção de `PlayerInBounds` violation e detecção de bounce loop em janela de 5 frames. Validar com `cargo clippy --all-targets --features dev-tools -- -D warnings && cargo test --all-targets --features dev-tools`.

## 5. Atualizar AGENTS.md e validação final

- [x] 5.1 Adicionar seção em `AGENTS.md` instruindo o agente de IA: ao investigar qualquer bug de gameplay, movimento, colisão ou portal, primeiro reproduzir o problema criando `/tmp/repro_scenario.json`, rodando `cargo run --features dev-tools --bin simulate -- /tmp/repro_scenario.json` e citando o frame falho do JSONL antes de alterar código de produção.
- [x] 5.2 Executar `cargo clippy --all-targets --features dev-tools -- -D warnings`, `cargo test --all-targets --features dev-tools` e `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main.rs|.*_tests.rs)" --summary-only` confirmando >= 90% de cobertura.
