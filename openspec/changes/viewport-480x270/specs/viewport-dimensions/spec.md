# Spec Delta: viewport-dimensions

## Purpose

Define e gerenciar as dimensões do viewport virtual (30 tiles × 16 px = 480×256 px), conversão de coordenadas tela→mundo, e margens verticais para o grid 2D top-down.

## ADDED Requirements

### Requirement: Viewport dimensions
O sistema SHALL manter um viewport virtual ortogonal com largura de 480px (30 tiles × 16px) e altura de 256px (16 tiles × 16px), resultando em uma área visível de jogo de 480×256 px dentro da janela de renderização.

#### Scenario: Viewport initialization
- **WHEN** camera::create_camera() é chamado
- **THEN** retorna Camera2D com target centrado (vec2(240.0, 136.0)) e zoom configurado para mapear o viewport virtual de 480×256 px na janela escalada

### Requirement: Screen-to-world conversion
O sistema SHALL converter coordenadas de pixel da tela em coordenadas do grid mundial usando as dimensões atualizadas do viewport, preservando a precisão das conversões com arredondamento para tiles inteiros.

#### Scenario: Successful screen to tile conversion
- **WHEN** uma posição na tela (screen_x, screen_y) é fornecida dentro dos limites do viewport
- **THEN** screen_to_tile() retorna um par de coordenadas de tile (u32, u32) correspondente à posição no grid mundial

#### Scenario: Edge of viewport conversion
- **WHEN** uma posição na tela está exatamente nas bordas do viewport virtual (0 ou 480px largura, 0 ou 256px altura)
- **THEN** screen_to_tile() retorna a coordenada de tile correspondente sem perda de precisão

### Requirement: Vertical margin handling
O sistema SHALL manter uma margem vertical interna de 14 px dentro do viewport virtual (320×180 original → 480×256 atual), posicionando o grid visível em 30×16 tiles com espaço interno para UI ou elementos decorativos.

#### Scenario: Vertical margin preservation
- **WHEN** a renderização inicia após a inicialização da câmera
- **THEN** as coordenadas Y do mundo mapeiam corretamente considerando a margem vertical de 14 px, mantendo consistência entre o grid visível e os limites da janela escalada

#### Scenario: Window scaling compatibility
- **WHEN** a janela tem resolução 960×540 (escala inteira 2x sobre o viewport virtual)
- **THEN** todas as conversões de coordenadas funcionam corretamente sem distorção, preservando a relação pixel-to-pixel entre viewport e janela escalada

## REMOVED Requirements

### Requirement: Legacy viewport dimensions
**Reason**: Viewport aumentado para melhor legibilidade e espaço de jogo
**Migration**: Atualizar código que referencia dimensões hardcoded 320/180 ou 20×11 tiles para usar as novas constantes do viewport (480/256, 30×16)
