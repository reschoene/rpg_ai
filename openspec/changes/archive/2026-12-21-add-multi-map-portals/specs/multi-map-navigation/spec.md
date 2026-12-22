# Spec Delta: Multi-Map Navigation com Portais

## Purpose

Define o carregamento dinâmico entre múltiplos mapas via portais com transição fade (0.2s fade-out e 0.2s fade-in) e anti-loop espacial estrito, mantendo isolamento total entre `src/core/` (puro, sem I/O) e `src/main.rs` / `src/platform/` (Imperative Shell).

## ADDED Requirements

### Requirement: PortalSystem encapsula cooldown espacial e máquina de estado de fade

O módulo `src/core/portal.rs` **SHALL** encapsular:
- `Portal { x: i32, y: i32, target_map_id: u8, target_x: i32, target_y: i32 }` (coordenadas em grid).
- `FadeState` com variantes `Idle`, `FadingOut` e `FadingIn`.
- `PortalSystem` com `can_trigger: bool`, `fade_state: FadeState`, `fade_alpha: f32` e `pending: Option<PendingPortal>`.
- `can_trigger` **SHALL** iniciar como `false` ao carregar ou trocar de mapa e só passar para `true` em um `tick()` onde a hitbox do player não sobreponha nenhum portal do mapa atual.
- `is_blocking_movement()` **SHALL** retornar `true` sempre que `fade_state != FadeState::Idle`.

#### Scenario: Player walks into portal and transitions to target coordinates

- **WHEN** o player move sua hitbox para sobrepor o portal `(x=19, y=3)` que aponta para `target_map_id: 1, target_x: 1, target_y: 3`, com `can_trigger == true`.
- **THEN** `PortalSystem` muda para `FadeState::FadingOut`, bloqueia movimento e anima `fade_alpha` de `0.0` até `1.0` em `0.2s`.

#### Scenario: Spatial anti-loop prevents immediate re-trigger on destination portal

- **WHEN** o player está parado exatamente sobre o portal de retorno em `(x=1, y=3)` no mapa destino, com `can_trigger == false`.
- **THEN** `can_trigger` permanece `false` em todos os ticks seguintes; somente após sair completamente da hitbox do portal `can_trigger` muda para `true`.

### Requirement: PortalSystem emite evento de trigger uma vez no pico do fade-out

Durante `FadeState::FadingOut`:
- `fade_alpha` **SHALL** avançar linearmente (`(fade_alpha + dt / 0.2).min(1.0)`).
- Apenas no tick em que `fade_alpha` atingir `1.0`, `WorldState::tick()` **SHALL** emitir uma única vez `GameEvent::PortalTriggered { target_map_id, target_x, target_y }`.
- Enquanto aguarda a chamada de `apply_map_transition()`, `fade_alpha` permanece `1.0` sem reemitir o evento em ticks subsequentes.

#### Scenario: Portal trigger event fires once when fade completes

- **WHEN** `fade_alpha` atinge `1.0` no final de `FadeState::FadingOut`.
- **THEN** `WorldState::tick()` emite exatamente uma `GameEvent::PortalTriggered` e mantém `fade_alpha = 1.0` sem reemitir em ticks subsequentes até `apply_map_transition()` ser chamado.

### Requirement: Data parser valida índice de mapa e coordenadas dos portais

O módulo `src/data/map.rs` **SHALL** prover:
- `parse_map_index(raw: &str) -> Result<HashMap<u8, String>, String>` para ler `assets/data/maps.json`.
- `parse_map_with_portals(raw: &str) -> Result<MapDataWithPortals, String>` validando:
  - `0 <= portal.x < width` e `0 <= portal.y < height`.
  - O tile em `(portal.x, portal.y)` no mapa de origem deve ser caminhável (não parede).
  - `portal.target_x >= 0` e `portal.target_y >= 0`.

#### Scenario: Invalid portal coordinates are rejected during parsing

- **WHEN** `parse_map_with_portals()` recebe um mapa com portal fora das dimensões (`portal.x >= width` ou `portal.y >= height`).
- **THEN** o parser retorna um `Err(String)` descrevendo a violação.

### Requirement: Índice de mapa JSON mapeia IDs para caminhos relativos completos

O arquivo `assets/data/maps.json` **SHALL** mapear chaves string de ID para o caminho relativo completo a partir da raiz do projeto:

```json
{
  "0": "assets/data/maps/map_0_village.json",
  "1": "assets/data/maps/map_1_forest.json",
  "2": "assets/data/maps/map_2_cave.json"
}
```

#### Scenario: Map ID resolution returns valid relative path

- **WHEN** o código solicita o mapa com ID `"1"`.
- **THEN** `maps.json` retorna `"assets/data/maps/map_1_forest.json"` como caminho relativo completo.

### Requirement: WorldState aplica transições de mapa sem I/O de arquivo

O struct `WorldState` em `src/core/world.rs` **SHALL**:
- Nunca importar `std::fs` ou `macroquad`.
- Prover `apply_map_transition(&mut self, data: MapDataWithPortals, target_x: i32, target_y: i32) -> Result<(), String>`, que substitui `grid`, posiciona o player em `(target_x * TILE_SIZE, target_y * TILE_SIZE)`, atualiza os portais e inicia `FadeState::FadingIn` (`fade_alpha = 1.0`, `can_trigger = false`).
- Prover `set_error_popup(&mut self, msg: String)`, que armazena a mensagem por `3.0` segundos e cancela o fade (`FadeState::Idle`, `fade_alpha = 0.0`).

#### Scenario: Missing target map triggers error popup and recovers control

- **WHEN** um portal aponta para `target_map_id: 99`, ausente em `assets/data/maps.json`, e `src/main.rs` falha ao resolver o ID chamando `world.set_error_popup(...)`.
- **THEN** `PortalSystem` cancela o fade (`Idle`, `fade_alpha = 0.0`), devolvendo o controle ao player, enquanto `render.rs` exibe o erro na tela por `3.0s`.

### Requirement: Render shell desenha overlay de fade e popups de erro

O módulo `src/platform/render.rs` **SHALL**:
- Desenhar um retângulo preto sobre toda a tela com opacidade `(fade_alpha * 255.0) as u8` sempre que `fade_alpha > 0.0`.
- Desenhar o texto de `error_popup` na tela enquanto o timer estiver ativo.

#### Scenario: Fade overlay and error popup are rendered during transitions

- **WHEN** `fade_alpha > 0.0` (durante fade-out, fade-in ou popup).
- **THEN** `render.rs` desenha o retângulo preto com opacidade proporcional a `fade_alpha` e, se houver `error_popup`, desenha o texto sobre a tela.
