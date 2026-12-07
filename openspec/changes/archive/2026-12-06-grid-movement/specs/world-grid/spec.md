# World Grid Spec Delta

## Purpose

Define o grid determinístico do mundo 2D com tile layout fixo (16x16px tiles, viewport virtual 320x180) e world bounds para contenção de entidades.

## ADDED Requirements

### Requirement: Grid deve ter dimensões fixas baseadas em viewport
O sistema SHALL manter um grid determinístico onde cada tile tem exatamente 16 pixels de largura e altura, cobrindo a área do viewport virtual de 320x180 pixels (totalizando 20 tiles horizontais x 11 tiles verticais).

#### Scenario: Grid inicialização com viewport padrão
- **WHEN** o jogo inicia ou reinicia o mundo
- **THEN** grid é criado com exatamente 20 colunas e 11 linhas de tiles, cada um medindo 16x16 pixels.

### Requirement: Tile bounds devem conter world content
O sistema SHALL garantir que todo conteúdo do mundo (tiles, entidades estáticas) esteja contido dentro dos limites do viewport virtual 320x180 pixels, sem overflow para fora da área visível.

#### Scenario: Conteúdo não excede viewport
- **WHEN** tiles são renderizados no grid inicial
- **THEN** todos os tiles estão posicionados entre (0,0) e (320, 176), respeitando a altura do viewport de 180 pixels.

### Requirement: Grid deve ser determinístico sem estado aleatório
O sistema SHALL criar o grid sempre da mesma forma quando inicializado com as mesmas configurações iniciais, garantindo comportamento reprodutível entre sessões e plataformas diferentes.

#### Scenario: Reinicialização produz mesmo layout
- **WHEN** mundo é reiniciado após uma sessão anterior
- **THEN** a estrutura do grid (dimensões, tile size) permanece idêntica à inicialização original.

### Requirement: Tile coordinates devem ser inteiros alinhados ao grid
O sistema SHALL mapear todas as coordenadas de entidades para tiles inteiros arredondando para baixo quando convertendo pixels em tile indices, garantindo que entidades sempre ocupem tiles completos e não fiquem "entre" tiles.

#### Scenario: Entidade posicionada entre tiles é arredondada
- **WHEN** jogador está na posição pixel (17, 23) dentro do grid
- **THEN** jogador ocupa o tile em coluna 1, linha 1 (floor division), não um estado intermediário.
