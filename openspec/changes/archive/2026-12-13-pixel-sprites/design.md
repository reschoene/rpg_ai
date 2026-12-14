# Design: pixel-sprites

## Context

Ver `proposal.md - Why` para motivação. O jogo atual usa retângulos sólidos em `src/platform/render.rs`:
- Tiles renderizados como `draw_rectangle()` com cores hex de `tiles.json`.
- Player desenhado como quadrado vermelho fixo (255, 80, 80).

Arquivos existentes:
- `assets/data/tiles.json` define tiles com `"sprite_index": null` ou valor numérico.
- `src/core/grid/collision.rs` tem struct `Player { x, y, direction }`.
- `src/platform/render.rs` implementa loop de renderização atual.

## Goals / Non-Goals

**Goals:**
- Integrar sprites de pixel art 16x16 px mantendo resolução virtual 480x270 px.
- Suportar fallback para cores quando `"sprite_index": null`.
- Carregar texturas assincronicamente uma vez em `main.rs` via `.await?`.
- Manter separação funcional: core puro sem macroquad, render recebe apenas refs imutáveis.

**Non-Goals:**
- Sprites de inimigos/NPCs (caberão em mudança futura).
- Animação completa com frames walk/run — inicialmente apenas idle por direção.
- Carregamento síncrono; usar `load_texture(path).await?` assíncrono no main loop inicial.

## Decisions

### D1: Sprite Sheets vs PNGs Individuais

**Decisão**: Usar sprite sheets grid-aligned em vez de PNGs individuais para cada tile/player frame.

**Racional:**
- Menos chamadas a disco (carregar 2 texturas vs N arquivos).
- Mais fácil gerenciar assets no futuro (adicionar novos tiles sem criar novo arquivo).
- Padrão da indústria para jogos pixel art.

### D2: Fallback para Cores Hex

**Decisão**: Manter cores hex em `tiles.json` como fallback quando `"sprite_index": null`.

**Racional:**
- Permite iterar sem depender de assets externos imediatamente.
- Mantém consistência visual enquanto sprites são criados.
- Fácil depuração (cores previsíveis vs texturas faltando).

### D3: Carregamento Assíncrono em main.rs

**Decisão**: Carregar texturas assincronicamente no início de `main.rs` com `.await?`, armazenar em struct dedicado importado por render.rs.

**Racional:**
- Garante que texturas estão prontas quando render começa.
- Evita carregar múltiplas vezes se app reinicia entre frames.
- Mantém separação: main é "shell imperativo", core/data são funcionais puros.

### D4: Mapeamento Direção → Frame Index

**Decisão**: Usar mapeamento simples 1→1 sem animação complexa inicialmente:
```rust
fn direction_to_frame_index(dir: Direction) -> u32 {
    match dir {
        Direction::North => 0,
        Direction::South => 1,
        Direction::West => 2,
        Direction::East => 3,
    }
}
```

**Racional:**
- Simplifica sprite sheet layout (4 frames lado a lado em grid de 64x16 px).
- Pode expandir para animação adicionando mais colunas no futuro.
- Consistente com enum `Direction` já existente em `collision.rs`.

### D5: Layout do Tileset e Player Sheet

**Decisão**: 
- Player sheet: `64x16` px (4 frames de 16x16 px lado a lado).
- Tileset: `32x16` px (2 tiles de 16x16 px lado a lado, floor=0, wall=1).

**Racional:**
- Player sheet horizontal compacto com todas direções em uma linha.
- Tileset pequeno suficiente para caber na memória sem overhead significativo.
- Fácil calcular posição: coluna = index % largura_tiles (2), linha = 0 sempre.

### D6: DrawTextureParams Configuration

**Decisão**: Usar `draw_texture_ex` com parâmetros explícitos:
```rust
DrawTextureParams {
    dest_size: Some(vec2(16.0, 16.0)),
    source: Some(Rect::new(x as f32 * 16.0, y as f32 * 16.0, 16.0, 16.0)),
    ..Default::default()
}
```

**Racional:**
- `dest_size` garante que sprite seja renderizado em tamanho correto na tela.
- `source` calculado com base no frame index (coluna × 16 px).
- Mantém consistência visual independente de resolução do window.

## Risks / Trade-offs

### [Risk] Textura não encontrada em assets/sprites/

**Mitigação:**
- Usar `.load_texture(path).await` com fallback para `None` no struct `SpriteAtlas`.
- Adicionar validação de arquivo existe antes de carregar (verificar com `std::fs::metadata`).
- Criar placeholders 16x16 px via script Python PIL se assets faltarem.

### [Risk] Sprite sheet mal dimensionado

**Mitigação:**
- Validar dimensões após carregar: `texture.width() == 64.0 && texture.height() == 16.0` para player, `32.0x16.0` para tileset.
- Se dimensão incorreta, log warning e usar fallback de cor (não crash).

### [Risk] Filtro de textura afeta performance

**Mitigação:**
- `.set_filter(FilterMode::Nearest)` é obrigatório para pixel art — não há alternativa que mantenha qualidade sem blur.
- Monitorar FPS se adicionar muitos sprites; otimizar batch drawing se necessário.

### [Trade-off] Carregamento assíncrono vs síncrono

**Decisão**: Usar `load_texture(path).await?` no main loop inicial (assíncrono com await).

**Racional:**
- Macroquad suporta async loading; overhead justificado para garantir texturas carregadas antes do primeiro frame.
- App inicia rápido, sprites pequenos (<10KB cada) cabem na memória sem problema.
