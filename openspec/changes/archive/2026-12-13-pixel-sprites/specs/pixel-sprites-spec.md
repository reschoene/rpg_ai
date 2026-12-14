# pixel-sprites: Carregamento e Renderização de Sprites

## Visão Geral

Este capability define como o sistema carrega, armazena e renderiza sprites de player e tiles a partir de sprite sheets grid-aligned. O sistema deve suportar fallback para cores quando `"sprite_index": null` no `tiles.json`.

---

## Requisitos

### R1: Carregamento Assíncrono Único

O sistema deve carregar texturas assincronicamente uma única vez durante inicialização em `main.rs`:
- `player_texture`: textura do sprite sheet de player (64x32 px).
- `tileset_texture`: textura do tileset (32 ou 48 px largura × 16 px altura).

Ambas as texturas devem ser carregadas via `load_texture()` e imediatamente receber `.set_filter(FilterMode::Nearest)` para manter qualidade pixel art.

### R2: Estrutura de Texturas

O sistema deve armazenar handles de textura em um struct dedicado (ex: `pub struct Sprites { player: Texture2D, tileset: Texture2D }`) acessível por `render.rs`. Este struct não pode importar `macroquad` diretamente — apenas recebe as texturas carregadas no main.

### R3: Renderização do Player com Direção

Ao desenhar o player, o sistema deve:
1. Ler o campo `direction` (North/South/West/East) de `Player`.
2. Selecionar frame baseado em direção + estado animado (idle/walk step).
3. Calcular rect source no sprite sheet 64x32 px:
   - Colunas 0-1 = frames idle, colunas 2-3 = frames walk.
   - Filas 0-1 = North/South, filas 2-3 = West/East (ou mapeamento consistente).
4. Desenhar sub-retângulo de 16x16 px usando `draw_texture_ex()` com source rect calculado.

### R4: Renderização do Tile com Fallback

Ao renderizar cada tile no grid, o sistema deve:
1. Ler `"sprite_index"` do objeto tile em `tiles.json`.
2. Se `sprite_index != null`: calcular posição no tileset (coluna = index % largura_tiles, linha = index / largura_tiles) e desenhar 16x16 px via `draw_texture_ex()`.
3. Se `sprite_index == null`: ignorar textura e desenhar retângulo sólido com cor hex do campo `"color"` no tile (convertendo para RGBA).

### R5: Mapeamento de Direção → Frame Index

O sistema deve mapear `(direction, animation_state)` para índice de frame único 0-3:
- North + idle = 0, South + idle = 1, West + idle = 2, East + idle = 3.
- North + walk = 4 (ou frames separados em sprite sheet maior).

Para simplicidade inicial, usar apenas frames idle (índices 0-3) e expandir para animação completa quando necessário.

### R6: Consistência de Grid no Tileset

O tileset deve ser grid-aligned com células 16x16 px. A largura total do tileset é 2 ou 3 tiles (32px ou 48px), permitindo indexar floor/wall lado a lado na mesma textura. O sistema não precisa suportar múltiplas linhas de tiles — apenas uma linha horizontal suficiente para o jogo atual.

---

## Cenários

### SC1: Player Move para Nova Direção

```
Given player está em (x, y) com direction = North
When player move East via Command::MoveEast
Then world.player.direction deve ser East após movimento bem-sucedido
And render.rs deve desenhar sprite do player na coluna de frames correspondente a East
```

### SC2: Tile sem Sprite Index

```
Given tile em (tx, ty) tem `"sprite_index": null` no tiles.json
When render loop processa este tile
Then sistema desenha retângulo sólido com cor hex convertida para RGBA
And não tenta acessar textura do tileset para este tile
```

### SC3: Tile com Sprite Index Válido

```
Given tile tem `"sprite_index": 0` (floor) no tiles.json
When render loop processa este tile
Then sistema calcula posição no tileset (coluna=0, linha=0)
And desenha sub-retângulo de 16x16 px da textura do tileset
```

### SC4: Inicialização com Sprites Carregados

```
Given main.rs chama load_texture() para player.png e tileset.png
When inicialização completa
Then world.state.sprites.player deve ser Texture2D válido
And world.state.sprites.tileset deve ser Texture2D válido
Both texturas devem ter .set_filter(FilterMode::Nearest) aplicado imediatamente
```

---

## Regras de Validação

- Nunca usar `.unwrap()` ou `.expect()` em `core/` ou `data/`. Usar `.saturating_*()`, `.min(...) as T`, ou fallback para cor padrão se textura falhar.
- Manter separação: `render.rs` recebe apenas `&Sprites` (immutable) e `&[GameEvent]`; não muta estado do jogo.
- Cobertura de linhas >= 90% em qualquer código novo em `src/core/` ou `src/data/`.
