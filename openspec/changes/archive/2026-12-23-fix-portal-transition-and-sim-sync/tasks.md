# Tasks

## Grupo: Corrigir MapTransitionTracker (tracker.rs)

- [x] Ler `src/bin/mod_impl/tracker.rs` e `src/bin/mod_impl/runner.rs` para entender a assinatura atual de `record_and_check`.
- [x] Alterar `runner.rs` para chamar `tracker.record_and_check(frame)` **apenas** quando um `GameEvent::PortalTriggered` for detectado no loop, não em cada frame.
- [x] Adicionar teste unitário em `src/bin/mod_impl/tracker_tests.rs` verificando que `record_and_check` só é invocado em frames com transição e que a violação é emitida apenas após 2 transições reais.
- [x] Validar com `cargo test --features dev-tools` e cobrir a função com >= 90%.

## Grupo: Alinhar runner.rs com main.rs no tratamento de PortalTriggered

- [x] Ler `src/main.rs` (linhas 61-83) e `src/bin/mod_impl/runner.rs` (linhas 47-64) para comparar a ordem de processamento de `PortalTriggered`.
- [x] Reordenar `runner.rs`: (1) mapear eventos para strings, (2) processar `PortalTriggered` (carregar mapa, chamar `apply_map_transition`), (3) construir `FrameSnapshot` com `map_id` atualizado.
- [x] Garantir que o evento `"PortalTriggered"` seja incluído em `events` do `FrameSnapshot` da frame em que o portal é acionado, antes de `apply_map_transition`.
- [x] Adicionar teste em `src/bin/mod_impl/runner_tests.rs` simulando uma transição de portal e verificando que `map_id` é atualizado e o evento está na snapshot correta.
- [x] Validar com `cargo test --features dev-tools`.

## Grupo: Corrigir PortalAntiLoopSafe (portal.rs e invariants.rs)

- [x] Ler `src/core/portal.rs` (`PortalSystem::new`, `start_fade_in`) e `src/core/world/invariants.rs` (`check_portal_anti_loop_safe`) para entender o estado atual de `can_trigger`.
- [x] Garantir que `apply_map_transition` (em `src/core/world/world_build.rs`) posicione o player em `(spawn.x * TILE_SIZE, spawn.y * TILE_SIZE)` longe do portal de destino, e que `can_trigger` permaneça `false` durante `FadingIn`.
- [x] Ajustar `check_portal_anti_loop_safe` para retornar `false` (violação) quando o player está imediatamente re-triggerando o portal no frame de transição.
- [x] Adicionar teste em `src/core/portal_tests.rs` e `src/core/world/invariants_tests.rs` verificando que `can_trigger = false` ao aterrissar em um portal de destino e que `PortalAntiLoopSafe` é respeitado.
- [x] Validar com `cargo test --features dev-tools`.

## Grupo: Validação final e teste headless

- [x] Criar um cenário de reprodução em `/tmp/repro_portal.json` reproduzindo o caminho original (East ao longo de `y = 96.0` em `map_0`).
- [x] Rodar `cargo run --features dev-tools --bin simulate -- /tmp/repro_portal.json` e verificar zero `InvariantViolation` e coordenadas de destino limpas.
- [x] Adicionar teste de regressão permanente em `src/bin/mod_impl/runner_tests.rs` com o cenário reproduzido.
- [x] Executar `! grep -rnE --include='*.rs' '((^|[^/])//([^/!]|$)|/\*)' src/` para garantir ausência de comentários.
- [x] Executar `cargo clippy --all-targets --features dev-tools -- -D warnings && cargo test --all-targets --features dev-tools`.
- [x] Executar `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only` para confirmar >= 90% de cobertura em `src/core/`.
