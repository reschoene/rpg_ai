# Proposal: Grid Movement System

## Why

O jogo precisa de uma base sólida para movimentação do jogador em um mundo 2D determinístico. Atualmente não existe sistema de grid, colisão ou renderização básica - apenas estrutura vazia. Esta mudança estabelece o fundamento necessário para qualquer gameplay subsequente.

## What Changes

- Implementar world grid com tiles de 16x16px sobre viewport virtual 320x180
- Adicionar movimentação ortogonal (cima/baixo/esquerda/direita) do jogador
- Detectar colisão contra paredes e limites do mapa
- Renderizar placeholder pixel art básico para validar visualmente

## Capabilities

### New Capabilities

- **grid-movement**: Sistema de grid determinístico com world bounds, tile collision detection, orthogonal player movement (N/S/E/W), e basic rendering layer. Inclui: `GridWorld`, `PlayerMovement`, `CollisionDetection`.

### Modified Capabilities

(nenhum)

## Impact

Novos módulos em `src/core/grid/` para lógica pura de grid/movimento/colisão; camada render em `src/render/world.rs`; estrutura inicial de world bounds e tile map placeholder. Nenhuma dependência externa adicionada - usa apenas stack existente (Rust + macroquad 0.4.14).

## Out of Scope

- Sistema de inventário, combate ou quests
- NPCs, diálogos ou eventos do mundo
- Texturas reais de sprites (apenas placeholders retangulares)
- IA básica para inimigos ou entidades móveis adicionais
