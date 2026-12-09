# Design: realtime-shell-refactor

## Context

O projeto atual (`rpg_v0`) segue uma arquitetura híbrida onde `src/render/world.rs` trata leitura de input do teclado (`read_movement_input()`) e `GameState::process_input()` (`src/state.rs`) acopla estado mutável com dependências gráficas. Isso viola o padrão **Functional Core, Imperative Shell** definido no `AGENTS.md` e dificulta a evolução para simulação em tempo real.

Esta refatoração migra para:
- **Functional Core (`src/core/`):** `WorldState` puro em `src/core/world.rs` com método `tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent>`, `SeededRng` reproduzível e tipos puros `Command` e `GameEvent`.
- **Imperative Shell (`src/platform/`):** Camada gráfica isolada com `platform/input.rs` (teclado → `Vec<Command>`), `platform/render.rs` (`&WorldState` + `&[GameEvent]` → desenho) e `platform/camera.rs`.

## Goals / Non-Goals

**Goals:**
- Separar estritamente leitura de input (`src/platform/input.rs`) da renderização (`src/platform/render.rs`) e da câmera (`src/platform/camera.rs`).
- Migrar `GameState` (`src/state.rs`) para `WorldState` em `src/core/world.rs` com simulação contínua `tick(dt, commands) -> Vec<GameEvent>`.
- Integrar `SeededRng` (`ChaCha8Rng`) dentro do `WorldState` (com `WorldState::with_seed(seed)` para testes determinísticos e `WorldState::new()` para runtime).
- Preservar integralmente `src/core/grid/` (`collision.rs` e `world.rs` atuais) sem enfraquecer invariantes ou testes existentes.
- Manter >= 90% de cobertura de linhas em `src/core/` e `src/data/` (excluindo `src/platform/` e `src/main.rs`) e < 200 linhas por arquivo de produção.

**Non-Goals:**
- Implementar mecânicas de combate, cooldowns ou IA de inimigos nesta mudança.
- Alterar o carregamento atual de `assets/data/tiles.json` ou adicionar spritesheets.
- Alterar o comportamento observável da movimentação e colisão no grid.

## Decisions

### 1. Estrutura Definitiva de Arquivos

```text
src/
├── lib.rs                           # Exporta: pub mod core; pub mod data; pub mod platform;
├── main.rs                          # Thin loop (~40 linhas): poll_commands -> world.tick -> draw_world
├── core/                            # FUNCTIONAL CORE (ZERO imports de macroquad)
│   ├── mod.rs                       # Declara e reexporta: command, event, grid, rng, world
│   ├── command.rs                   # NOVO (~25 linhas): enum Command
│   ├── event.rs                     # NOVO (~25 linhas): enum GameEvent
│   ├── rng.rs                       # NOVO (~45 linhas): struct SeededRng(ChaCha8Rng)
│   ├── rng_tests.rs                 # NOVO (~50 linhas): testes de determinismo por seed
│   ├── world.rs                     # NOVO (~90 linhas): struct WorldState + tick(dt, commands)
│   ├── world_tests.rs               # NOVO (~140 linhas): testes migrados de state_tests.rs + tick()
│   └── grid/                        # MANTIDO INTACTO (apenas chamadas externas ajustadas se necessário)
│       ├── mod.rs
│       ├── collision.rs             # 86 linhas (intacto)
│       ├── collision_tests.rs       # 154 linhas (intacto)
│       └── world_tests.rs           # 185 linhas (intacto)
├── data/                            # MANTIDO INTACTO
│   ├── mod.rs
│   └── tiles.rs
└── platform/                        # IMPERATIVE SHELL (Única camada com macroquad além de main.rs)
    ├── mod.rs                       # Declara camera, input, render
    ├── camera.rs                    # NOVO (~30 linhas): Camera2D 320x180 (sem from_display_rect)
    ├── input.rs                     # NOVO (~50 linhas): poll_commands() -> Vec<Command>
    └── render.rs                    # NOVO (~80 linhas): draw_world(&WorldState, &[GameEvent])
```

*(Arquivos removidos após migração: `src/state.rs`, `src/state_tests.rs` e `src/render/*`.)*

### 2. Tipos Puros no Core (`Command`, `GameEvent` e `SeededRng`)

Definidos em `src/core/` para que tanto `core/` quanto `platform/` possam importá-los sem dependência circular:

```rust
// src/core/command.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    MoveNorth,
    MoveSouth,
    MoveWest,
    MoveEast,
}

// src/core/event.rs
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    PlayerMoved { x: i32, y: i32 },
    MovementBlocked,
}

// src/core/rng.rs
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[derive(Debug, Clone)]
pub struct SeededRng(ChaCha8Rng);

impl SeededRng {
    pub fn from_seed(seed: u64) -> Self {
        Self(ChaCha8Rng::seed_from_u64(seed))
    }
}
```
*(Nota: `SeededRng` não deve derivar `PartialEq` diretamente se `ChaCha8Rng` não o implementar; `WorldState` pode implementar getters específicos em vez de `PartialEq` global, ou encapsular a comparação nos testes).*

### 3. `WorldState` e `tick(dt, commands)` em `src/core/world.rs`

Migra `GameState` (`src/state.rs`) preservando exatamente a mesma lógica de movimentação e colisão de `grid/`:

```rust
pub struct WorldState {
    pub grid: GridWorld,
    pub player: Player,
    pub rng: SeededRng,
    pub elapsed_time: f32,
}

impl WorldState {
    pub fn with_seed(seed: u64) -> Self { /* inicializa grid, player e SeededRng::from_seed(seed) */ }

    pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent> {
        self.elapsed_time += dt;
        let mut events = Vec::new();
        for &command in commands {
            // Reutiliza exatamente a lógica existente de movimentação/colisão de grid/
            // Emite GameEvent::PlayerMoved ou GameEvent::MovementBlocked
        }
        events
    }
}
```

### 4. Camada `platform/` Desacoplada

- **`src/platform/input.rs`**: Lê teclas (`W/Up`, `S/Down`, `A/Left`, `D/Right`) via `macroquad::prelude::is_key_pressed` e devolve `Vec<Command>`.
- **`src/platform/render.rs`**: Recebe `world: &WorldState` (**imutável**) e `_events: &[GameEvent]` para desenhar o grid e o jogador usando `Camera2D` explícito (`target: vec2(160.0, 90.0), zoom: vec2(2.0 / 320.0, 2.0 / 180.0)`).

## Risks / Trade-offs

- **[Risco] Quebra de assinatura nos testes antigos (`state_tests.rs`)**
  **Mitigação:** Migrar os casos de teste de `src/state_tests.rs` para `src/core/world_tests.rs`, adaptando apenas o setup para `WorldState::with_seed(42)` e `world.tick(0.016, &[Command::...])`, mantendo 100% das asserções comportamentais originais.
- **[Risco] Clippy reclamar de código morto em `SeededRng` ou `GameEvent` antes do combate existir**
  **Mitigação:** Exercitar todos os métodos públicos de `SeededRng`, `WorldState` e variantes de `GameEvent` nos testes unitários (`rng_tests.rs` e `world_tests.rs`), evitando `#[allow(dead_code)]`.
- **[Risco] Alteração acidental nas regras de colisão durante a migração**
  **Mitigação:** Não modificar `src/core/grid/collision.rs` nem `src/core/grid/collision_tests.rs`; apenas delegar a elas a partir de `WorldState::tick()`.
