# Proposal

## Why

O simulador headless (`--bin simulate`) diverge do loop principal (`main.rs`) na sincronização de transições de portal, gerando falsos positivos em `MapBounceLoopDetected`, desalinhamento de `map_id` e violações de `PortalAntiLoopSafe`. Isso quebra a determinística replay e a detecção de loops, exigindo correção para manter a simulação fiel ao comportamento do jogo.

## What Changes

- `src/bin/mod_impl/tracker.rs`: `record_and_check` deve registrar apenas transições reais (`GameEvent::PortalTriggered`), não cada frame.
- `src/bin/mod_impl/runner.rs`: Sincronizar 1:1 com `main.rs` — registrar o evento na snapshot, carregar o mapa alvo e chamar `apply_map_transition` com coordenadas alvo.
- `src/core/portal.rs` e `src/core/world/invariants.rs`: Corrigir `can_trigger`/`apply_map_transition` para garantir que `can_trigger = false` ao aterrissar em/perto de um portal de destino, limpando apenas ao sair da sobreposição.

## Capabilities

### New Capabilities

- `portal-transition-sync`: Garante que transições de mapa via portal sejam sincronizadas entre o simulador headless e o loop principal, incluindo registro de eventos, carregamento de mapas alvo e prevenção de anti-loops.

## Impact

Arquivos: `src/bin/mod_impl/{tracker,runner}.rs`, `src/core/portal.rs`, `src/core/world/invariants.rs`. Necessita teste headless reproduzindo o cenário (`/tmp/repro_portal.json`) e cobertura >= 90% em `src/core/`.

### Fora de Escopo

Novos portais, novos mapas, mudanças de API de `WorldState` ou features de fade não relacionadas.
