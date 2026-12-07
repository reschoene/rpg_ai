# Design: Grid Movement System

## Context

O projeto RPG Pixel Art usa Rust + macroquad 0.4.14 com separação estrita entre lógica pura (`src/core/`), renderização (`src/render/`) e dados estáticos (`assets/data/*.json`). O mundo tem viewport virtual de 320x180 pixels sobre um grid determinístico de tiles 16x16px (20×11 tiles).

## Goals / Non-Goals

**Goals:**
- Estabelecer estrutura base para world grid com bounds fixos e tile layout consistente
- Implementar movimentação ortogonal do jogador com colisão contra paredes e limites
- Criar camada de renderização básica que valida visualmente o estado do mundo (placeholders)

**Non-Goals:**
- Texturas reais ou sprites complexos - apenas retângulos pixel art como placeholders
- NPCs, diálogos, combate ou inventário nesta mudança inicial
- IA para entidades móveis além do jogador

## Decisions

### Arquitetura de Grid e World Bounds

| Aspecto | Decisão | Racional | Alternativas Consideradas |
|---------|---------|----------|---------------------------|
| Tile size fixa | 16x16 pixels hardcoded no grid init | Simplifica colisão, evita cálculos por frame; alinhamento perfeito ao viewport 320×180 (exatamente 20×11 tiles) | Tiles variáveis baseados em conteúdo - adicionaria complexidade desnecessária para MVP |
| World bounds como const | `pub const WORLD_WIDTH_TILES: u32 = 20;` e `pub const WORLD_HEIGHT_TILES: u32 = 11;` no módulo grid | Garante consistência, fácil de testar unitariamente | Bounds calculados dinamicamente a partir do viewport atual - quebraria determinismo entre sessões |

### Separação Core vs Render (Invariante)

| Camada | Responsabilidade | Importa macroquad? |
|--------|------------------|--------------------|
| `src/core/grid/` | GridWorld, tile map logic, collision detection | NÃO |
| `src/render/world.rs` | Draw tiles, camera transform, input handling | SIM (única camada permitida) |

**Racional:** Mantém pureza determinística da lógica de jogo. Testes unitários do core não dependem de janela gráfica ou eventos de renderização. Colisão é 100% baseada em estado lógico, não pixels na tela.

### Estrutura de Dados para Tile Map

```rust
// src/core/grid/world.rs - assinaturas principais:

#[derive(Debug, Clone, PartialEq)]
pub struct GridWorld {
    pub tiles: Vec<Tile>,           // [y * WIDTH_TILES + x] flat vec, 16x16 px cada tile
    pub bounds: WorldBounds,        // (0..20) × (0..11)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub id: u32,                    // unique identifier per tile
    pub is_wall: bool,              // collision flag
    pub sprite_index: Option<u8>,   // placeholder texture index (None = empty)
}

// src/core/grid/collision.rs - assinaturas de colisão:

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    South,
    West,
    East,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub x: i32,                     // pixel X coord, converted to tile index via div_euclid(16)
    pub y: i32,                     // pixel Y coord, converted to tile index via div_euclid(16)
    pub direction: Direction,       // N/S/E/W enum
}

// src/render/world.rs - renderização básica via Macroquad (sem objeto Context):

pub fn draw_world(world: &GridWorld, player: &Player) { /* ... */ }
```

### Colisão Determinística por Tile Index

**Abordagem:** Converter posição pixel do jogador para tile indices via divisão inteira (`x.div_euclid(TILE_SIZE as i32)`) antes de verificar colisão. Isso garante que o resultado seja idêntico entre plataformas e sessões, independente de variações sub-pixel na renderização, e evita *underflow* em bordas negativas.

### Input Handling Simplificado

| Tecla | Ação |
|-------|------|
| W/↑   | Tentar mover North (colisão check) |
| S/↓   | Tentar mover South |
| A/←   | Tentar mover West |
| D/→   | Tentar mover East |

**Racional:** Teclas canônicas para RPGs 2D. Mapeamento direto sem deadzone complexa - se colisão falha, movimento é cancelado no mesmo frame de input.

### Placeholder Rendering Strategy

- Cada tile renderizado com `draw_rectangle` usando cor baseada em tipo (parede = cinza escuro, chão = bege claro)
- Viewport virtual `320x180` via `Camera2D` do Macroquad com `FilterMode::Nearest`
- Sprite index opcional para futura textura real; atualmente ignora e desenha retângulo sólido

## Risks / Trade-offs

| Risco | Impacto Potencial | Mitigação |
|-------|-------------------|-----------|
| Colisão baseada em tile index pode falhar se jogador estiver "entre" tiles durante movimento rápido | Jogador preso ou atravessando paredes acidentalmente | Limitar deslocamento do jogador a 16px/passo (exatamente 1 tile); colisão check antes de aplicar delta de posição |
| World bounds hardcoded podem não escalar para mapas maiores no futuro | Refatoração necessária ao expandir mundo além de 20×11 tiles | Documentar como const; fácil alterar em `world_bounds.rs` se necessário. MVP foca neste tamanho fixo. |

### Trade-off: Simplicidade vs Flexibilidade

**Decisão:** Priorizar simplicidade (tile size fixo, bounds hardcoded) sobre flexibilidade dinâmica para o MVP. Justificativa: RPGs pixel art clássicos usam grids fixos; complexidade de tiles variáveis não traz benefício imediato e aumenta superfície de bugs. Se futuro requisito exigir world dinâmico ou zoom, refatoração é mais barata do que começar com arquitetura complicada.
