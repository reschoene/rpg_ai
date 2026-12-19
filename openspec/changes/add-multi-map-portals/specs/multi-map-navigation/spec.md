# Multi-Map Navigation Specification

## Overview

Define o carregamento dinâmico entre múltiplos mapas via portais com transição fade (0.2s fade-out e 0.2s fade-in) e anti-loop espacial estrito, mantendo isolamento total entre `src/core/` (puro, sem I/O) e `src/main.rs` / `src/platform/` (Imperative Shell).

---

## Requirements

### PortalSystem SHALL manage spatial cooldown and fade state machine

O módulo `src/core/portal.rs` **SHALL** encapsular:
- `Portal { x: i32, y: i32, target_map_id: u8, target_x: i32, target_y: i32 }` (coordenadas em grid).
- `FadeState` com variantes `Idle`, `FadingOut` e `FadingIn`.
- `PortalSystem` com `can_trigger: bool`, `fade_state: FadeState`, `fade_alpha: f32` e `pending: Option<PendingPortal>`.
- `can_trigger` **SHALL** iniciar como `false` ao carregar ou trocar de mapa e só passar para `true` em um `tick()` onde a hitbox do player não sobreponha nenhum portal do mapa atual.
- `is_blocking_movement()` **SHALL** retornar `true` sempre que `fade_state != FadeState::Idle`.

### PortalSystem SHALL emit trigger event once at peak fade-out

Durante `FadeState::FadingOut`:
- `fade_alpha` **SHALL** avançar linearmente (`(fade_alpha + dt / 0.2).min(1.0)`).
- Apenas no tick em que `fade_alpha` atingir `1.0`, `WorldState::tick()` **SHALL** emitir uma única vez `GameEvent::PortalTriggered { target_map_id, target_x, target_y }`.
- Enquanto aguarda a chamada de `apply_map_transition()`, `fade_alpha` permanece `1.0` sem reemitir o evento em ticks subsequentes.

### Data parser SHALL validate map index and portal coordinates

O módulo `src/data/map.rs` **SHALL** prover:
- `parse_map_index(raw: &str) -> Result<HashMap<u8, String>, String>` para ler `assets/data/maps.json`.
- `parse_map_with_portals(raw: &str) -> Result<MapDataWithPortals, String>` validando:
  - `0 <= portal.x < width` e `0 <= portal.y < height`.
  - O tile em `(portal.x, portal.y)` no mapa de origem deve ser caminhável (não parede).
  - `portal.target_x >= 0` e `portal.target_y >= 0`.

### Map index JSON SHALL map IDs to full relative paths

O arquivo `assets/data/maps.json` **SHALL** mapear chaves string de ID para o caminho relativo completo a partir da raiz do projeto:

```json
{
  "0": "assets/data/maps/map_0_village.json",
  "1": "assets/data/maps/map_1_forest.json",
  "2": "assets/data/maps/map_2_cave.json"
}
```

### WorldState SHALL apply map transitions without file I/O

O struct `WorldState` em `src/core/world.rs` **SHALL**:
- Nunca importar `std::fs` ou `macroquad`.
- Prover `apply_map_transition(&mut self, data: MapDataWithPortals, target_x: i32, target_y: i32) -> Result<(), String>`, que substitui `grid`, posiciona o player em `(target_x * TILE_SIZE, target_y * TILE_SIZE)`, atualiza os portais e inicia `FadeState::FadingIn` (`fade_alpha = 1.0`, `can_trigger = false`).
- Prover `set_error_popup(&mut self, msg: String)`, que armazena a mensagem por `3.0` segundos e cancela o fade (`FadeState::Idle`, `fade_alpha = 0.0`).

### Render shell SHALL draw fade overlay and error popups

O módulo `src/platform/render.rs` **SHALL**:
- Desenhar um retângulo preto sobre toda a tela com opacidade `(fade_alpha * 255.0) as u8` sempre que `fade_alpha > 0.0`.
- Desenhar o texto de `error_popup` na tela enquanto o timer estiver ativo.

---

## Scenarios

### Scenario: Player walks into portal and transitions to target coordinates

1. Player está em `map_0_village.json` com `can_trigger == true`.
2. Player move sua hitbox para sobrepor o portal `(x=19, y=3)` que aponta para `target_map_id: 1, target_x: 1, target_y: 3`.
3. `PortalSystem` muda para `FadeState::FadingOut`, bloqueia movimento e anima `fade_alpha` de `0.0` até `1.0` em `0.2s`.
4. No tick em que `fade_alpha == 1.0`, `WorldState::tick()` emite `GameEvent::PortalTriggered { target_map_id: 1, target_x: 1, target_y: 3 }`.
5. `src/main.rs` resolve `"1"` em `assets/data/maps.json`, lê `assets/data/maps/map_1_forest.json`, parseia e chama `world.apply_map_transition(data, 1, 3)`.
6. O player nasce em `(1 * 16, 3 * 16)` na floresta com `can_trigger == false` e `FadeState::FadingIn` anima `fade_alpha` de `1.0` até `0.0` em `0.2s`.

### Scenario: Spatial anti-loop prevents immediate re-trigger on destination portal

1. Após `apply_map_transition()`, o player está parado exatamente sobre o portal de retorno em `(x=1, y=3)` no mapa destino, com `can_trigger == false`.
2. Nos ticks seguintes, mesmo parado ou se movendo dentro da área do portal, o overlap continua verdadeiro e `can_trigger` permanece `false`.
3. Somente após o player sair completamente da hitbox do portal, `can_trigger` muda para `true`, permitindo reativação futura.

### Scenario: Missing target map triggers error popup and recovers control

1. Um portal aponta para `target_map_id: 99`, ausente em `assets/data/maps.json`.
2. Ao emitir `PortalTriggered`, `src/main.rs` falha ao resolver o ID e chama `world.set_error_popup(...)`.
3. `PortalSystem` cancela o fade (`Idle`, `fade_alpha = 0.0`), devolvendo o controle ao player, enquanto `render.rs` exibe o erro na tela por `3.0s`.
