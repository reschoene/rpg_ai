# Design

## Context

Vê proposal.md - Why. O simulador headless (`--bin simulate`) diverge do loop principal (`main.rs`) no tratamento de transições de portal, gerando falsos positivos em `MapBounceLoopDetected`, desalinhamento de `map_id` e violações de `PortalAntiLoopSafe`. Os artefatos identificados são: `src/bin/mod_impl/tracker.rs`, `src/bin/mod_impl/runner.rs`, `src/core/portal.rs` e `src/core/world/invariants.rs`.

## Goals / Non-Goals

**Goals:**
- Sincronizar o registro de eventos de portal (`PortalTriggered`) entre o simulador headless e o loop principal.
- Garantir que `MapTransitionTracker` registre apenas transições reais de mapa, não cada frame.
- Alinhar o comportamento de `apply_map_transition` e `can_trigger` para prevenir anti-loops.
- Manter `src/core/` puro (sem `macroquad`, sem I/O de arquivo).

**Non-Goals:**
- Adicionar novos portais, mapas ou features de fade não relacionadas.
- Alterar APIs públicas de `WorldState` ou `PortalSystem`.
- Mudar o loop principal de `main.rs`.

## Decisions

### Decisão 1: `MapTransitionTracker::record_and_check` recebe chamada apenas em frames com transição real

**Racional:** O bug atual é que `record_and_check(frame)` é chamado em cada frame (linha 71 de `runner.rs`), registrando movimento como transição. A correção é chamar `record_and_check` **apenas** quando um `GameEvent::PortalTriggered` for detectado.

**Alternativa considerada:** Adicionar um flag `bool transition_occurred` no `FrameSnapshot` e verificar em `record_and_check`. Rejeitada porque polui o DTO com estado interno da simulação; melhor manter o chamado condicional no `runner`.

**Arquivo afetado:** `src/bin/mod_impl/runner.rs` — mover a chamada `tracker.record_and_check(frame)` para dentro do bloco `if let GameEvent::PortalTriggered`.

### Decisão 2: Alinhar `runner.rs` com `main.rs` no tratamento de `PortalTriggered`

**Racional:** O loop principal (linhas 61-83 de `main.rs`) processa o evento, carrega o mapa alvo e chama `apply_map_transition`. O `runner.rs` (linhas 47-64) faz a mesma coisa, mas a ordem de processamento difere: o `events` é construído antes de `apply_map_transition`, causando o desalinhamento de `map_id` na snapshot.

**Alternativa considerada:** Refatorar `WorldState` para emitir o evento com as coordenadas e deixar o `runner` processar tudo em uma única pass. Rejeitada porque `WorldState::tick` já retorna `Vec<GameEvent>`; a separação é intencional.

**Arquivos afetados:** `src/bin/mod_impl/runner.rs` — reordenar: (1) mapear eventos para strings, (2) processar `PortalTriggered` (carregar mapa, chamar `apply_map_transition`), (3) construir `FrameSnapshot` com `map_id` atualizado.

### Decisão 3: Corrigir `PortalAntiLoopSafe` via `can_trigger` em `apply_map_transition`

**Racional:** Ao aterrissar em um portal de destino, `can_trigger` deve permanecer `false` até o player sair da hitbox do portal. O `PortalSystem::new()` inicializa `can_trigger = false`, mas `apply_map_transition` chama `start_fade_in()` que também define `can_trigger = false`. O problema é que o player pode estar já sobre o portal de destino ao aterrissar.

**Alternativa considerada:** Adicionar verificação explícita de posição do player em `apply_map_transition`. Rejeitada porque a lógica de hitbox já existe em `PortalSystem::tick()`. Melhor garantir que o player seja posicionado longe do portal de destino no JSON do mapa, e manter `can_trigger = false` durante `FadingIn`.

**Arquivos afetados:** `src/core/world/world_build.rs` (`apply_map_transition`), `src/core/portal.rs` (`start_fade_in`), `src/core/world/invariants.rs` (`check_portal_anti_loop_safe`).

### Decisão 4: Manter assinaturas existentes, não adicionar novos parâmetros

**Racional:** As regras de projeto proíbem alterar APIs públicas. `apply_map_transition(&mut self, data: MapDataWithPortals)` já existe; não adicionamos `target_x`, `target_y` como parâmetros. As coordenadas estão dentro de `data.spawn`.

**Arquivo afetado:** Nenhum — mantemos as assinaturas.

## Risks / Trade-offs

- [Risco] O JSON dos mapas de destino pode posicionar o spawn exatamente sobre o portal de retorno, causando violação de `PortalAntiLoopSafe`.
  - **Mitigação:** Especificar que `data.spawn` em mapas de destino deve estar a pelo menos 1 tile de distância do portal de retorno; validar no parser (`src/data/map.rs`).

- [Risco] `apply_map_transition` posiciona o player em `(spawn.x * TILE_SIZE, spawn.y * TILE_SIZE)`; se o player já estiver sobre o portal de destino, `can_trigger` pode voltar para `true` prematuramente.
  - **Mitigação:** Garantir que `PortalSystem::new()` inicialize `can_trigger = false` e `start_fade_in()` mantenha `false` durante `FadingIn`. O player só sai do portal após o fade-in completo.

- [Risco] Teste headless deve reproduzir o cenário exato que gerou o JSONL problemático.
  - **Mitigação:** Incluir tarefa explícita de rodar `cargo run --features dev-tools --bin simulate -- /tmp/repro_portal.json` e verificar 0 violações.
