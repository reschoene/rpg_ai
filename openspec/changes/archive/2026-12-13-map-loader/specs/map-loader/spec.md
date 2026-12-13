# map-loader Specification

## Purpose

Carregar um único mapa 2D top-down persistente a partir de assets/data/map.json com grid de tiles (0=floor, 1=solid wall), spawn point em tile válido, validação de dimensões > 0, count exato de células e spawn dentro dos bounds em tile floor.

## ADDED Requirements

### Requirement: Mapa deve ter dimensões válidas
O sistema SHALL validar que width > 0 e height > 0 no JSON do mapa, rejeitando arquivos com dimensões inválidas durante a inicialização.

#### Scenario: Dimensões positivas aceitas
- **WHEN** assets/data/map.json contém width=30 e height=17
- **THEN** o sistema carrega o mapa sem erro e usa essas dimensões para criar o grid de tiles.

#### Scenario: Width zero rejeitado
- **WHEN** assets/data/map.json tem width=0 ou valor negativo
- **THEN** o sistema falha ao carregar com mensagem de erro indicando que width deve ser maior que 0.

### Requirement: Altura do mapa válida
O sistema SHALL validar que height > 0 no JSON do mapa, garantindo uma altura mínima para o grid vertical.

#### Scenario: Height positiva aceita
- **WHEN** assets/data/map.json contém height=17
- **THEN** o sistema carrega o mapa sem erro e usa essa altura para criar as linhas de tiles verticais.

### Requirement: Count exato de células no grid
O sistema SHALL validar que width × height seja igual ao número total de células (tiles) no array do grid, garantindo integridade dos dados.

#### Scenario: Grid completo com count correto
- **WHEN** assets/data/map.json tem width=30, height=17 e um tile grid com 510 elementos (30×17)
- **THEN** o sistema carrega o mapa sem erro e usa cada célula do grid para determinar colisão.

#### Scenario: Grid incompleto rejeitado
- **WHEN** assets/data/map.json tem width=30, height=17 mas um tile grid com menos ou mais de 510 elementos
- **THEN** o sistema falha ao carregar com mensagem indicando que count não corresponde a width × height.

### Requirement: Tile IDs válidos no grid
O sistema SHALL validar que cada célula do grid contenha apenas os valores conhecidos (0=floor, 1=solid wall), rejeitando tiles desconhecidos.

#### Scenario: Floor tile aceito
- **WHEN** uma célula do grid tem valor 0
- **THEN** o sistema trata essa célula como chão passável durante colisão e renderização.

#### Scenario: Wall tile aceito
- **WHEN** uma célula do grid tem valor 1
- **THEN** o sistema trata essa célula como parede sólida para colisão e renderização.

### Requirement: Spawn point dentro dos bounds em floor tile
O sistema SHALL validar que spawn {x, y} esteja dentro dos limites (0 ≤ x < width, 0 ≤ y < height) e posicione-se em uma célula do grid com valor de tile igual a 0 (floor).

#### Scenario: Spawn válido aceito
- **WHEN** assets/data/map.json tem spawn {x=5, y=3} onde o tile em [5,3] é floor (valor 0)
- **THEN** o sistema inicializa o jogador na posição spawn e permite movimentação a partir dali.

#### Scenario: Spawn fora dos bounds rejeitado
- **WHEN** assets/data/map.json tem spawn {x=31, y=5} onde x >= width
- **THEN** o sistema falha ao carregar com erro indicando que spawn está fora do grid.

#### Scenario: Spawn em tile sólido rejeitado
- **WHEN** assets/data/map.json tem spawn {x=2, y=8} mas o tile em [2,8] é wall (valor 1)
- **THEN** o sistema falha ao carregar com erro indicando que spawn deve estar em um floor tile.
