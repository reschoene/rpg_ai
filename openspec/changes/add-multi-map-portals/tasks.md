# Tasks: Multi-Map Portals Implementation

## Grupo 1: Arquivos de dados e mapas JSON
- [x] Criar `assets/data/maps.json` mapeando IDs `"0"`, `"1"`, `"2"` para `assets/data/maps/map_0_village.json`, `map_1_forest.json` e `map_2_cave.json`
- [x] Criar `assets/data/maps/map_0_village.json` a partir de `assets/data/map.json` adicionando `"name": "village"` e array `"portals"`
- [x] Criar `assets/data/maps/map_1_forest.json` e `assets/data/maps/map_2_cave.json` com layouts distintos e portais bidirecionais entre os 3 mapas

## Grupo 2: Parser de portais e índice em `src/data/map.rs`
- [x] Adicionar `PortalData`, `MapDataWithPortals`, `parse_map_with_portals(&str)` (validando bounds e tile caminhável) e `parse_map_index(&str)` em `src/data/map.rs`
- [x] Criar/atualizar testes unitários em `src/data/map_tests.rs` cobrindo portais válidos, fora dos limites, em parede e parsing de `maps.json`
- [x] Validar `cargo test` e confirmar que `src/data/map.rs` permanece abaixo de 200 linhas (112 linhas)

## Grupo 3: Módulo puro `src/core/portal.rs` e evento
- [ ] Adicionar variant `PortalTriggered { target_map_id: u8, target_x: i32, target_y: i32 }` em `src/core/event.rs`
- [ ] Criar `src/core/portal.rs` (< 180 linhas, zero `std::fs`) com `Portal`, `FadeState`, `PendingPortal` e `PortalSystem` (overlap AABB, `can_trigger` espacial e fade 0.2s out / 0.2s in)
- [ ] Criar `src/core/portal_tests.rs` testando máquina de estados do fade, bloqueio de movimento e anti-loop espacial

## Grupo 4: Integração no `WorldState` (`src/core/world.rs` e `tick_logic.rs`)
- [x] Extrair lógica de `tick()` para `src/core/world/tick_logic.rs` para manter `src/core/world.rs` abaixo de 200 linhas
- [ ] Integrar `PortalSystem`, `error_popup`, `from_map_data_with_portals()`, `apply_map_transition()` e `set_error_popup()` em `src/core/world.rs`
- [ ] Adicionar testes de integração em `src/core/world_tests.rs` para disparo de portal, transição de coordenadas e recuperação de erro

## Grupo 5: Renderização e Shell (`src/platform/render.rs` e `src/main.rs`)
- [ ] Atualizar `src/platform/render.rs` para desenhar overlay preto de fade (`fade_alpha`) e banner de `error_popup`
- [ ] Atualizar `src/main.rs` para carregar `assets/data/maps.json`, iniciar no mapa `"0"` e reagir a `GameEvent::PortalTriggered` com `apply_map_transition` ou `set_error_popup`
- [ ] Executar validação final: auditoria de comentários, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo llvm-cov` (>= 90%) e `wc -l` (< 200 linhas)
