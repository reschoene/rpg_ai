# Spec Delta: Art Assets Upgrade

## Purpose

Gerencia a renderização correta dos spritesheets do jogador e tilesets, validando dimensões dinamicamente e suportando animação completa nas quatro direções (North/South/West/East) conforme especificado nos guias de arte.

## ADDED Requirements

### Requirement: Player sprite deve ser carregado com grade 4x4
O sistema SHALL carregar o spritesheet do jogador (`assets/sprites/player.png`) apenas quando suas dimensões forem `96.0 x 96.0` pixels, organizando-o em uma grade de 4 colunas por 4 linhas com células de `24.0 x 24.0` pixels cada.

#### Scenario: Carregamento bem-sucedido do player sprite
- **WHEN** o arquivo `assets/sprites/player.png` existe e tem dimensões `96.0 x 96.0`
- **THEN** a textura é carregada com `FilterMode::Nearest` e armazenada no `SpriteAtlas.player`

#### Scenario: Carregamento falha por dimensões inválidas
- **WHEN** o arquivo existe mas tem dimensões diferentes de `96.0 x 96.0` (ex: `256x16`, `64x16`)
- **THEN** a textura não é carregada e `SpriteAtlas.player` permanece `None`

#### Scenario: Arquivo do player sprite não existe
- **WHEN** o arquivo `assets/sprites/player.png` não existe no disco
- **THEN** a textura não é carregada e `SpriteAtlas.player` permanece `None`

### Requirement: Tileset deve suportar dimensões expansíveis dinamicamente
O sistema SHALL validar que as dimensões do tileset sejam múltiplos de 16.0 pixels (`width >= 16.0 && height >= 16.0`) e calcular o número de colunas disponíveis via `cols = (texture.width() / 16.0) as u32`, permitindo tiles adicionais além dos 6 originais.

#### Scenario: Tileset com dimensões válidas
- **WHEN** o arquivo `assets/sprites/tileset.png` existe e tem largura/altura múltiplos de 16.0 (ex: `96x16`, `320x176`)
- **THEN** a textura é carregada com `FilterMode::Nearest` e o número de colunas é calculado dinamicamente

#### Scenario: Tileset com dimensões inválidas
- **WHEN** o arquivo existe mas tem largura ou altura não múltiplos de 16.0 (ex: `32x16`)
- **THEN** a textura não é carregada e `SpriteAtlas.tileset` permanece `None`

#### Scenario: Arquivo do tileset não existe
- **WHEN** o arquivo `assets/sprites/tileset.png` não existe no disco
- **THEN** a textura não é carregada e `SpriteAtlas.tileset` permanece `None`

### Requirement: Renderização do player deve usar offset vertical correto
O sistema SHALL renderizar o sprite do jogador com um offset vertical de `-8.0` pixels na coordenada Y, mantendo a hitbox de `16x16` pixels alinhada aos pés do personagem dentro da grade de tile.

#### Scenario: Renderização em direção North (parado)
- **WHEN** o player tem `direction = Direction::North` e está parado
- **THEN** o sprite é desenhado usando frame index 0 com offset Y de `-8.0` pixels, mostrando a animação idle

#### Scenario: Renderização em direção South (caminhada)
- **WHEN** o player tem `direction = Direction::South` e está se movendo
- **THEN** o sprite é desenhado usando frame index 1 com offset Y de `-8.0` pixels, alternando entre frames step1/step2

#### Scenario: Renderização em direção West (caminhada)
- **WHEN** o player tem `direction = Direction::West` e está se movendo
- **THEN** o sprite é desenhado usando frame index 2 com offset Y de `-8.0` pixels, alternando entre frames step1/step2

#### Scenario: Renderização em direção East (caminhada)
- **WHEN** o player tem `direction = Direction::East` e está se movendo
- **THEN** o sprite é desenhado usando frame index 3 com offset Y de `-8.0` pixels, alternando entre frames step1/step2

### Requirement: Renderização do tile deve calcular posição dinamicamente na grade expansível
O sistema SHALL calcular a posição da fonte (source rectangle) para cada tile baseado no índice sprite e nas dimensões totais do tileset, permitindo acesso a todos os tiles disponíveis na textura.

#### Scenario: Tile com índice 0 (grama lisa)
- **WHEN** `sprite_index = Some(0)` é passado para o renderizador
- **THEN** o sistema desenha usando source rectangle `(0.0, 0.0)` com tamanho de destino `16x16` pixels

#### Scenario: Tile com índice N na grade expansível
- **WHEN** um tile com qualquer índice válido dentro das dimensões do tileset é solicitado
- **THEN** o sistema calcula a posição X via `(index % cols) * 16.0` e desenha no tamanho de destino `16x16` pixels

#### Scenario: Fallback quando textura não está carregada
- **WHEN** `SpriteAtlas.tileset.is_none()` ou nenhum sprite_index é fornecido
- **THEN** o sistema desenha um retângulo sólido com a cor de fallback especificada (cinza para paredes, marrom claro para chão)
