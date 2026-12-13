# Proposal: pixel-sprites

## Why

O jogo atual renderiza tiles e player como retângulos sólidos com cores hardcoded. Para transformar isso em um RPG de ação 2D autêntico, precisamos integrar sprites de pixel art que respondam ao estado do mundo (direção do player, tipo de tile). Sem sprites, o visual é genérico; com eles, ganhamos personalidade e direção clara para futuras expansões como combate e inventário.

## What Changes

- **Novo sistema de sprites**: Carregar texturas assíncronamente em `main.rs` via `load_texture()`, aplicar `.set_filter(FilterMode::Nearest)`.
- **Spritesheets grid-aligned**: 
  - `assets/sprites/player.png` (64x32 px = 4×2 frames de player 16x16).
  - `assets/sprites/tileset.png` (32/48x16 px = tiles indexados por `sprite_index`).
- **Fallback para cores**: Quando `"sprite_index": null`, manter renderização com cor hex do `tiles.json`.

## Capabilities

### New Capabilities

- **pixel-sprites**: Carregar e desenhar sprites de player (4 direções × 2 frames) e tiles (floor/wall) a partir de sprite sheets, mantendo fallback para cores quando sem textura.

## Impact

Arquivos afetados:
- `src/platform/render.rs`: Substituir `draw_rectangle()` por `draw_texture_ex()` com source rect.
- `assets/sprites/`: Adicionar PNGs (criar placeholders via Python PIL).
- `assets/data/tiles.json`: Manter estrutura existente, usar `"sprite_index"` para decidir qual textura carregar ou cor fallback.

**Fora de Escopo**: Sprites de inimigos/NPCs (caberão em mudança futura como `realtime-combat`).
