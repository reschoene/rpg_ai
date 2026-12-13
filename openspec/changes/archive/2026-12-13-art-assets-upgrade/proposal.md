# Proposal: Upgrade de Assets de Arte para RPG 2D Pixel Art

## Why

O projeto atual possui assets de arte com dimensões incorretas (player.png em `64x16` px e tileset.png em `32x16` px) que não seguem as especificações do guia de arte. Isso impede a renderização correta dos sprites, o ciclo de animação adequado para caminhada e o uso completo da grade 4x4 definida nas diretrizes. A atualização é necessária para alinhar os assets com as especificações oficiais (`96x96` px para player em grade 4x4 com células `24x24`, tileset expansível validando múltiplos de 16px) e habilitar a animação completa nas quatro direções (North, South, West, East).

## What Changes

- **Player Spritesheet**: Atualizar para `96x96` px com grade 4x4 (`24x24` px por célula), mapeando as linhas às direções North/South/West/East e incluindo frames de animação `[idle, step1, idle, step2]`.
- **Tileset Expansível**: Remover trava fixa de `32x16` px em `sprites.rs`, validar apenas múltiplos de 16px (`width >= 16.0 && height >= 16.0`) e suportar IDs base de terreno (grama, estrada, rocha, pedra).
- **Placeholders**: Atualizar script gerador para criar placeholders corretos (`player.png` em `96x96`, tileset em `96x16`).

## Capabilities

### New Capabilities

- **art-assets-upgrade**: Gerenciar a atualização de assets gráficos (spritesheets, tilesets) com validação dinâmica e renderização alinhada às especificações do guia de arte.

## Impact

Arquivos afetados:
- `assets/sprites/player.png` - Atualizado para grade 4x4 (`96x96`)
- `assets/sprites/tileset.png` - Expandido para suportar múltiplos tiles
- `assets/data/tiles.json` - Estrutura atualizada com IDs de terreno base
- `src/platform/sprites.rs` - Validação relaxada e cálculo dinâmico de colunas/linhas
- `docs/art/art-guide-player.md` - Tabela de linhas atualizada para North/South/West/East
