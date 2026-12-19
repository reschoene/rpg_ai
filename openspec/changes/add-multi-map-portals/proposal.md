# Proposal: Multi-Map Portals with Fade Transition

## Why

O jogo atual suporta apenas um único mapa carregado de `assets/data/map.json`. Jogadores precisam explorar múltiplos ambientes (vila, floresta, caverna) com transições suaves via portais. Este change adiciona suporte a mapas múltiplos indexados em JSON e teleporte automático com fade entre eles.

## What Changes

- **Novo índice de mapas**: `assets/data/maps.json` mapeia IDs numéricos para os caminhos completos dos arquivos de mapa.
- **Arquivos de mapa separados**: Cada mapa fica em seu próprio JSON (`assets/data/maps/map_0_village.json`, `map_1_forest.json`, `map_2_cave.json`).
- **Portais declarativos no JSON**: Array `"portals"` em cada mapa define origem `(x, y)` e destino `(target_map_id, target_x, target_y)` explícitos, sem tile mágico.
- **Transição com fade (0.2s out / 0.2s in)**: Overlay preto animado bloqueia movimento durante a troca de mapa e dispara a carga no pico do fade-out.
- **Anti-loop espacial estrito**: Flag booleana `can_trigger` inicia `false` ao entrar no mapa e só retorna a `true` quando a hitbox do player sai de todos os portais.
- **Imperative Shell isolada**: `src/main.rs` resolve caminhos via `maps.json`, lê os arquivos do disco e repassa os dados parseados ao `WorldState`.

## Capabilities

### New Capabilities

- `multi-map-navigation`: Gerencia navegação dinâmica entre múltiplos mapas via portais com fade transition (0.2s out / 0.2s in) e anti-loop espacial estrito.

## Impact

**Arquivos novos:**
- `src/core/portal.rs` - `Portal`, `FadeState`, `PortalSystem` (overlap, anti-loop espacial e máquina de estados do fade)
- `src/core/world/tick_logic.rs` - Extração da lógica de tick para manter `src/core/world.rs` abaixo de 200 linhas
- `assets/data/maps.json` - Índice JSON mapeando IDs para caminhos dos mapas
- `assets/data/maps/map_0_village.json` - Mapa inicial (village)
- `assets/data/maps/map_1_forest.json` - Novo mapa (forest)
- `assets/data/maps/map_2_cave.json` - Novo mapa (cave)

**Arquivos modificados:**
- `src/core/event.rs` - Variant `GameEvent::PortalTriggered { target_map_id, target_x, target_y }`
- `src/core/world.rs` - Integração com `PortalSystem`, `apply_map_transition()` e `error_popup` (zero `std::fs`)
- `src/data/map.rs` - `PortalData`, `MapDataWithPortals`, `parse_map_with_portals()` e `parse_map_index()`
- `src/platform/render.rs` - Renderização do overlay preto de fade e do popup de erro temporário
- `src/main.rs` - Leitura de `maps.json`, carregamento síncrono de mapas e tratamento de `GameEvent::PortalTriggered`

**Fora de Escopo:**
- Persistência de inventário ou estado de inimigos entre mapas.
- Portais dinâmicos criados ou alterados em tempo de execução.
