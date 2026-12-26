# portal-transition-sync Specification

## Purpose

Sincronizar o simulador headless (`--bin simulate`) com o loop principal (`main.rs`) no tratamento de transições de portal, corrigindo falsos positivos em `MapBounceLoopDetected`, desalinhamento de `map_id` e violações de `PortalAntiLoopSafe`. A simulação deve emitir um trace JSONL idêntico ao que o loop principal produziria.

## ADDED Requirements

### Requirement: Tracker registra apenas transições reais de mapa

O `MapTransitionTracker` em `src/bin/mod_impl/tracker.rs` **SHALL** registrar `record_and_check(frame)` apenas quando um evento `GameEvent::PortalTriggered` real for detectado no frame atual, mantendo uma fila deslizante de 5 frames para detectar loops de bounce.

#### Scenario: Tracker não dispara falsos positivos em frames sem transição

- **WHEN** o player move 5 frames sem atravessar nenhum portal.
- **THEN** `record_and_check` NÃO é chamado nesses frames e nenhuma violação `MapBounceLoopDetected` é emitida.

#### Scenario: Tracker detecta loop de bounce real entre mapas

- **WHEN** o player atravessa 3 portais consecutivos em 4 frames (mapa 0 -> 1 -> 0 -> 1), registrando `record_and_check` apenas nos frames 1, 2 e 3.
- **THEN** frames 2 e 3 emitem `violations: ["MapBounceLoopDetected: 2 map transitions in 5 frames"]`.

### Requirement: Runner sincroniza 1:1 com main.rs no tratamento de PortalTriggered

O `run_simulation()` em `src/bin/mod_impl/runner.rs` **SHALL** processar `GameEvent::PortalTriggered` registrando o evento na frame atual, carregar o mapa alvo e chamar `apply_map_transition` antes de construir o `FrameSnapshot`, usando `target_x * TILE_SIZE` e `target_y * TILE_SIZE` para reposicionar o player.

#### Scenario: Evento de portal é registrado na frame atual

- **WHEN** o player atravessa um portal no frame 17 e `PortalTriggered` é emitido.
- **THEN** o `FrameSnapshot` do frame 17 inclui `"PortalTriggered"` em `events` e `map_id` ainda reflete o mapa de origem até que `apply_map_transition` seja chamado.

#### Scenario: Player é repositionado para target_x/target_y após transição

- **WHEN** `apply_map_transition` é chamado com `target_x = 21, target_y = 3`.
- **THEN** o player no `FrameSnapshot` do frame seguinte está em `[416.0, 48.0]` (coordenadas em pixels, `21 * TILE_SIZE`, `3 * TILE_SIZE`).

### Requirement: Invariância PortalAntiLoopSafe é respeitada ao aterrissar em portal destino

O `check_portal_anti_loop_safe()` em `src/core/world/invariants.rs` **SHALL** retornar `true` (sem violação) quando o player está em `FadingOut` ou `FadingIn` sobre o portal de destino, pois isso é parte normal da transição.

#### Scenario: Player não re-triggera portal de destino ao aterrissar

- **WHEN** o player aterrissa exatamente em `(target_x=1, target_y=3)` sobre o portal de retorno e `can_trigger = false`.
- **THEN** `can_trigger` permanece `false` até o player sair da hitbox do portal; `check_portal_anti_loop_safe()` retorna `true` apenas após sair.

#### Scenario: PortalAntiLoopSafe não reporta violação ao re-triggerar em FadingOut

- **WHEN** o player está sobre o portal de destino com `can_trigger = false` e `fade_state = FadingOut`.
- **THEN** `check_portal_anti_loop_safe()` retorna `true` (sem violação), pois `FadingOut` é parte normal da transição.

## MODIFIED Requirements

### Requirement: Tracker registra apenas transições reais de mapa (modificado)

- **BEFORE:** `record_and_check(frame)` era chamado a cada frame do simulador.
- **AFTER:** `record_and_check(frame)` é chamado **apenas** quando um evento `PortalTriggered` é detectado no frame atual.

#### Scenario: Tracker não dispara falsos positivos em frames sem transição

- **WHEN** o player move 5 frames sem atravessar nenhum portal.
- **THEN** `record_and_check` NÃO é chamado nesses frames e nenhuma violação `MapBounceLoopDetected` é emitida.

#### Scenario: Tracker detecta loop de bounce real entre mapas

- **WHEN** o player atravessa 3 portais consecutivos em 4 frames (mapa 0 -> 1 -> 0 -> 1), registrando `record_and_check` apenas nos frames 1, 2 e 3.
- **THEN** frames 2 e 3 emitem `violations: ["MapBounceLoopDetected: 2 map transitions in 5 frames"]`.

### Requirement: Runner sincroniza 1:1 com main.rs no tratamento de PortalTriggered (modificado)

- **BEFORE:** O runner processava eventos em ordem, mas não aplicava `apply_map_transition` antes de construir o snapshot, causando `map_id` desalinhado.
- **AFTER:** O runner processa `PortalTriggered`, registra o evento, carrega o mapa alvo, chama `apply_map_transition` **antes** de construir o `FrameSnapshot`, garantindo sincronia com `main.rs`.

#### Scenario: Evento de portal é registrado na frame atual

- **WHEN** o player atravessa um portal no frame 17 e `PortalTriggered` é emitido.
- **THEN** o `FrameSnapshot` do frame 17 inclui `"PortalTriggered"` em `events` e `map_id` ainda reflete o mapa de origem até que `apply_map_transition` seja chamado.

#### Scenario: Player é repositionado para target_x/target_y após transição

- **WHEN** `apply_map_transition` é chamado com `target_x = 21, target_y = 3`.
- **THEN** o player no `FrameSnapshot` do frame seguinte está em `[416.0, 48.0]` (coordenadas em pixels, `21 * TILE_SIZE`, `3 * TILE_SIZE`).

### Requirement: Invariância PortalAntiLoopSafe é respeitada ao aterrissar em portal destino (modificado)

O `check_portal_anti_loop_safe()` em `src/core/world/invariants.rs` **SHALL** retornar `true` (sem violação) quando o player está em `FadingOut` ou `FadingIn` sobre o portal de destino, pois isso é parte normal da transição, não um loop.

- **BEFORE:** `check_portal_anti_loop_safe()` retornava `false` (violação) quando o player estava em `FadingOut` sobre o portal de destino.
- **AFTER:** `check_portal_anti_loop_safe()` retorna `true` (sem violação) quando o player está em `FadingOut` ou `FadingIn`, pois isso é parte normal da transição, não um loop.

#### Scenario: Player não re-triggera portal de destino ao aterrissar

- **WHEN** o player aterrissa exatamente em `(target_x=1, target_y=3)` sobre o portal de retorno e `can_trigger = false`.
- **THEN** em todos os ticks seguintes, `can_trigger` permanece `false` até o player sair da hitbox do portal; `check_portal_anti_loop_safe()` retorna `true` (sem violação) apenas após sair.

#### Scenario: PortalAntiLoopSafe não reporta violação ao re-triggerar em FadingOut

- **WHEN** o player está sobre o portal de destino com `can_trigger = false` e `fade_state = FadingOut`.
- **THEN** `check_portal_anti_loop_safe()` retorna `true` (sem violação), pois `FadingOut` é parte normal da transição.
