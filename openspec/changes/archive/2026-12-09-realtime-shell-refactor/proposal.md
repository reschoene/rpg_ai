# Proposal: realtime-shell-refactor

## Why

O projeto atual viola o padrão **Functional Core, Imperative Shell** exigido pelo `AGENTS.md`: a camada de renderização (`src/render/world.rs`) trata leitura de input do teclado e o estado híbrido em `GameState` (`src/state.rs`) mistura lógica pura com dependências gráficas. Isso acopla a simulação ao engine `macroquad` antes da hora e dificulta a evolução para um Action RPG 2D em tempo real.

A refatoração é necessária para:
1. Separar estritamente a captura de input (`src/platform/input.rs`) da renderização (`src/platform/render.rs`).
2. Evoluir o núcleo puro (`src/core/`) para simulação contínua via `world.tick(dt, commands) -> Vec<GameEvent>` com aleatoriedade reproduzível (`SeededRng`).
3. Preservar 100% do comportamento atual de movimentação/colisão no grid e manter **>= 90% de cobertura** em `src/core/` e `src/data/` (excluindo `src/platform/`).

## What Changes

- **BREAKING**: Migrar `GameState` (`src/state.rs`) para `WorldState` na raiz do núcleo puro (`src/core/world.rs`), desacoplado de `macroquad` e orquestrando `grid::GridWorld`.
- **BREAKING**: Criar tipos puros de entrada, saída e aleatoriedade em `src/core/`: `Command` (`src/core/command.rs`), `GameEvent` (`src/core/event.rs`) e `SeededRng` (`src/core/rng.rs`).
- **BREAKING**: Substituir `src/render/` por `src/platform/` (`input.rs`, `render.rs`, `camera.rs`), movendo `read_movement_input()` para `src/platform/input.rs` (retornando `Vec<Command>`) e restringindo `src/platform/render.rs` a leitura imutável (`&WorldState` + `&[GameEvent]`).
- **BREAKING**: Introduzir `WorldState::tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent>` preservando integralmente as regras existentes de grid e colisão.
- **Removal**: Eliminar `src/state.rs`, `src/render/` e qualquer import de `macroquad` fora de `src/main.rs` e `src/platform/`.
- **Modification**: Reestruturar `src/main.rs` para orquestração mínima (`poll_commands` → `world.tick` → `draw_world`).

## Capabilities

### New Capabilities

- **realtime-simulation**: Define a simulação contínua do mundo via `WorldState::tick(dt, commands)` que processa intenções puras (`Command`), utiliza `SeededRng` injetado e emite eventos puros (`Vec<GameEvent>`), mantendo o determinismo nos testes unitários.

### Modified Capabilities

- N/A: Refatoração puramente arquitetural — preserva integralmente os requisitos e invariantes funcionais de movimentação e colisão no grid já implementados.

## Impact

**Arquivos criados:**
- `src/core/command.rs`: Enum puro `Command` representando intenções do jogador.
- `src/core/event.rs`: Enum puro `GameEvent` representando eventos emitidos pela simulação.
- `src/core/rng.rs` + `src/core/rng_tests.rs`: Wrapper `SeededRng` (`ChaCha8Rng`) reproduzível por seed.
- `src/core/world.rs` + `src/core/world_tests.rs`: `WorldState` e `tick(dt, commands)` (< 200 linhas).
- `src/platform/mod.rs`, `src/platform/input.rs`, `src/platform/render.rs`, `src/platform/camera.rs`: Camada imperativa isolando `macroquad`.

**Arquivos deletados:**
- `src/state.rs` (migrado para `src/core/world.rs` e `src/main.rs`)
- `src/render/*` (substituído por `src/platform/*`)

**Dependências adicionadas a `Cargo.toml`:**
- `rand = "0.8"`: Geração de números aleatórios para eventos e combate futuro.
- `rand_chacha = "0.3"`: `ChaCha8Rng` determinístico com seed controlada no `WorldState`.
