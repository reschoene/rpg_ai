# Spec Delta: Headless Simulation com CLI Determinístico

## Purpose

Define uma capacidade de simulação determinística, sem GUI, que permite agentes de IA reproduzir, bissecar e diagnosticar bugs de gameplay, física, portal e RNG via cenários JSON e traces JSONL. A simulação deve seguir estritamente o loop Imperative Shell existente de `src/main.rs`, manter `src/core/` puro (sem `macroquad`, sem I/O de arquivo) e emitir traces estruturados para análise.

## ADDED Requirements

### Requirement: CLI simula estado do mundo com seed determinístico e inputs

O binário `simulate` em `src/bin/simulate.rs` **SHALL** prover uma interface de linha de comando:

- `cargo run --features dev-tools --bin simulate -- <scenario.json>` (outputs JSONL para stdout).
- **SHALL** ler o cenário JSON contendo `seed: u64` (usa `SeededRng::from_seed`), `initial_map_id: u8`, `player_pos: Option<(f32, f32)>`, `max_frames: u32`, `dt: f32` (padrão `0.016`), e `inputs: Vec<{ start_frame, end_frame, commands: Vec<String> }>`.
- **SHALL** carregar `assets/data/maps.json` e `assets/data/tiles.json` via `data::map::parse_map_index` e `data::tiles::load_tile_defs`, replicando exatamente o setup inicial de `src/main.rs`.
- **SHALL** inicializar `WorldState` com o mapa inicial (`initial_map_id: 0` se não especificado), `SeededRng::from_seed(seed)`, e player na posição padrão se `player_pos` for `None`.
- **SHALL** replicar o loop Imperative Shell: a cada frame, aplicar comandos de input (movimento ortogonal 4 direções), tickar `WorldState::tick(dt, &commands)`, processar eventos `GameEvent::PortalTriggered` carregando o mapa alvo e chamando `apply_map_transition`, e verificar invariâncias.

#### Scenario: Simulation starts from a seeded random state

- **WHEN** o cenário JSON especifica `seed: 12345` e `initial_map_id: 0`.
- **THEN** `SeededRng::from_seed(12345)` é criado e `WorldState` carrega o mapa inicial com o gerador de números aleatórios sincronizado, garantindo comportamento idêntico a uma sessão de jogo determinística.

#### Scenario: Simulation handles player movement and collision

- **WHEN** o cenário JSON contém `inputs: [{ start_frame: 0, end_frame: 10, commands: ["move_up"] }]` e o player está em um tile adjacente a uma parede.
- **THEN** o simulador aplica `move_up` por frame, bloqueando o movimento quando colide contra paredes, e emite um trace JSON por frame com a posição atual do player.

### Requirement: JSONL trace emite uma linha por frame com estado estruturado

O simulador **SHALL** emitir exatamente uma linha JSON por frame para stdout, seguindo o formato:

```json
{"frame": 0, "elapsed_time": 0.000, "map_id": 0, "player_pos": [1.0, 1.0], "player_dir": "down", "portal_blocking": false, "events": [], "violations": []}
```

- **SHALL** incluir `frame: u32` (contador de frames), `elapsed_time: f32` (tempo acumulado), `map_id: u8` (ID do mapa atual), `player_pos: [x, y]` (coordenadas em f32), `player_dir: string` (uma de `["up", "down", "left", "right", "none"]`), `portal_blocking: bool`, `events: [string]` (lista de nomes de eventos do frame, ex: `"PlayerMoved"`, `"MovementBlocked"`, `"PortalTriggered"`), e `violations: [string]` (lista de mensagens de violação de invariância detectadas no frame).
- **SHALL** emitir uma linha ao final do frame, ou imediatamente quando um evento `PortalTriggered` é gerado, e uma linha final após `max_frames` frames ou fim da execução.
- **SHALL** incluir `portal_blocking: true` sempre que `portals.is_blocking_movement()` retorna `true` (durante fade-out ou fade-in).

#### Scenario: Trace line includes portal blocking state during fade

- **WHEN** o player entra em um portal e `FadeState` muda para `FadingOut`.
- **THEN** as linhas de trace emitidas durante o fade têm `portal_blocking: true` e `player_dir: "none"` enquanto o movimento está bloqueado.

### Requirement: Simulação detecta loops de bounce de mapa como violação de invariância

O simulador **SHALL** detectar loops de bounce de mapa (>= 2 transições de mapa dentro de 5 frames consecutivos) e registrar como violação de invariância em nível de simulação:

- **SHALL** manter um contador de transições de mapa recentes e uma janela deslizante de 5 frames.
- **SHALL** emitir `violations: ["MapBounceLoopDetected"]` em cada frame após a segunda transição dentro da janela de 5 frames.
- **SHALL** continuar simulando após detectar o loop, para permitir biseccionamento posterior.

#### Scenario: Map bounce loop is flagged as violation

- **WHEN** o player atravessa 3 portais consecutivos em 4 frames (mapa 0 -> 1 -> 0 -> 1).
- **THEN** frames 2 e 3 (após a segunda transição) emitem `violations: ["MapBounceLoopDetected"]` no trace JSONL.

### Requirement: Módulo invariants valida invariâncias de estado do core

O módulo `src/core/world/invariants.rs` **SHALL** prover:

- `WorldInvariant` enum com variantes: `PlayerInBounds`, `PortalInBounds`, `TimeNonNegative`, `FadeBlockingConsistent`, `PortalAntiLoopSafe`, `MapBounceSafe`.
- `InvariantViolation { kind: WorldInvariant, detail: String }` struct.
- `WorldState::check_invariants(&self) -> Vec<InvariantViolation>` que verifica:
  - `PlayerInBounds`: hitbox do player dentro dos limites do grid atual (`0 <= player.x < width * TILE_SIZE` e `0 <= player.y < height * TILE_SIZE`).
  - `PortalInBounds`: todas as coordenadas de portal fonte dentro do grid (`0 <= portal.x < width` e `0 <= portal.y < height`).
  - `TimeNonNegative`: `elapsed_time >= 0.0` e `!elapsed_time.is_nan()` e `!elapsed_time.is_infinite()`.
  - `FadeBlockingConsistent`: `portals.is_blocking_movement()` é igual ao estado de fade ativo (fade_alpha > 0.0 implica bloqueio).
  - `PortalAntiLoopSafe`: quando `can_trigger == true`, o player não está imediatamente re-triggerando o mesmo portal no mesmo frame de transição.
  - `MapBounceSafe`: (validação em nível de simulação, emitida pelo binário quando >= 2 transições em 5 frames).

#### Scenario: Player out of bounds triggers invariant violation

- **WHEN** o player move sua hitbox para `x = width * TILE_SIZE` (fora do grid).
- **THEN** `check_invariants()` retorna `Vec<InvariantViolation>` contendo uma violação de `WorldInvariant::PlayerInBounds` com `detail` descrevendo a posição fora dos limites.

#### Scenario: Time advances negatively triggers violation

- **WHEN** `elapsed_time` é negativo ou NaN (ex: via `dt` negativo ou estado corrompido).
- **THEN** `check_invariants()` retorna uma violação de `WorldInvariant::TimeNonNegative` com `detail` descrevendo o valor inválido.

### Requirement: Binário de simulação não polui o core com serialização

Os DTOs de serialização (`SimulateScenario`, `FrameSnapshot`, `InvariantViolationSnapshot`) **SHALL** residir nos módulos do binário `src/bin/simulate.rs` (ou em um submodule `src/bin/simulate/serde.rs`), sem adicionar campos ou derives `serde` aos structs de `src/core/`.

- **SHALL** usar `serde_json::to_string` para converter `FrameSnapshot` em JSON e `serde_json::from_str` para ler o cenário de entrada.
- **SHALL** evitar `#[derive(Serialize, Deserialize)]` em structs de `src/core/`, mantendo o core livre de dependências de serialização direta.

#### Scenario: Scenario JSON deserializa em DTO de simulação

- **WHEN** o cenário JSON contém `{"seed": 1, "initial_map_id": 0, "max_frames": 10, "dt": 0.016, "inputs": []}`.
- **THEN** `serde_json::from_str::<SimulateScenario>(&json)` deserializa sem erro, criando um objeto de cenário pronto para simulação.

## Capabilities

- **headless-simulation**: defines a deterministic simulation capability with JSONL traces, invariants, and CLI interface.
