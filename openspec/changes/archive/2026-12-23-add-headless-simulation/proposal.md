# Proposal: add-headless-simulation

## Why

O projeto atual não possui uma forma determinística de reproduzir, bisseccionar e diagnosticar bugs de gameplay, física, portais ou RNG sem a GUI. Agentes de IA e engenheiros dependem de testes manuais e observações visuais, o que impede a reprodução fiel de falhas e a geração de traces estruturados para depuração. Adicionar um simulador headless resolve esse gap, permitindo que qualquer bug seja reproduzido via JSON, analisado frame a frame e verificado contra invariâncias de estado.

## What Changes

- **Novo binário `simulate`**: CLI determinístico (`cargo run --features dev-tools --bin simulate -- <scenario.json>`) que executa a simulação do mundo e emite um trace JSONL com frame, tempo, player, portais, eventos e violações.
- **Invariâncias de runtime**: módulo `src/core/world/invariants.rs` com `WorldInvariant` enum e `check_invariants()` que valida `PlayerInBounds`, `PortalInBounds`, `TimeNonNegative`, `FadeBlockingConsistent` e `PortalAntiLoopSafe`.
- **Feature gate `dev-tools`**: `[features] dev-tools = []` em `Cargo.toml` e binário opcional via `required-features = ["dev-tools"]`, excluindo a ferramenta de debug em builds de release.
- **Workflow de depuração em AGENTS.md**: seção obrigatória que exige o agente de IA reproduzir qualquer bug via `/tmp/repro_scenario.json` e citar o frame falho do trace JSONL antes de editar código.
- **Arquitetura funcional pura**: `invariants.rs` e o binário `simulate` não importam `macroquad` nem fazem I/O direto no core; DTOs de serialização ficam nos módulos do binário.

## Capabilities

### New Capabilities

- **headless-simulation**: capacidade de simulação sem GUI e depuração determinística via traces JSONL e invariâncias de estado, permitindo que agentes de IA reproduzam e bisseccionem bugs de gameplay, física, portais e RNG sem a interface gráfica.

## Impact

- **Código**: `src/core/world/invariants.rs` (lógica pura de validação), `src/bin/simulate.rs` (CLI headless), modificação de `Cargo.toml` (feature gate), seção em `AGENTS.md`.
- **APIs**: `WorldState::check_invariants() -> Vec<InvariantViolation>` novo método público em `core/world.rs`.
- **Dados**: novos DTOs de serialização (`SimulateScenario`, `FrameSnapshot`, `InvariantViolationSnapshot`) nos módulos do binário `simulate`, sem poluir `src/core/`.
- **Testes**: `invariants_tests.rs` e `simulate_tests.rs` como irmãos dedicados, mantendo a separação de testes do projeto.

## Fora de Escopo

- **Novas mecânicas de jogo**: o simulador não altera regras de combate, inventário, IA ou geração de mapas. Apenas executa o estado existente.
- **Persistência de trace**: o trace JSONL é emitido apenas em stdout, sem gravação em arquivos ou banco de dados.
- **Mock de macroquad**: nenhuma abstração ou trait de mock da plataforma; o core permanece 100% livre de dependências gráficas.
