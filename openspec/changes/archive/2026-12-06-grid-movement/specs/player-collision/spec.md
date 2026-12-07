# Player Collision Spec Delta

## Purpose

Define a movimentação ortogonal do jogador (cima/baixo/esquerda/direita) com detecção de colisão contra paredes, limites do mundo e outros obstáculos no grid.

## ADDED Requirements

### Requirement: Movimentação deve ser restrita aos 4 direções ortogonais
O sistema SHALL permitir que o jogador se mova apenas nas quatro direções cardinais (cima/baixo/esquerda/direita) sem diagonais, garantindo movimento em grid alinhado.

#### Scenario: Movimento para cima é válido
- **WHEN** jogador pressiona tecla de mover "cima" e não há obstáculo na direção norte do tile atual
- **THEN** jogador se move exatamente 16 pixels (altura de um tile) para o tile adjacente ao norte, sem movimento parcial.

#### Scenario: Movimento diagonal é ignorado
- **WHEN** jogador tenta combinar entrada de duas teclas simultaneamente (ex: cima + direita)
- **THEN** sistema processa apenas uma direção por frame ou ignora a combinação até que uma única direção seja válida.

### Requirement: Colisão deve impedir movimento através de paredes
O sistema SHALL detectar colisão contra tiles marcados como parede/sólido e impedir o jogador de entrar nesses tiles, mantendo-o no tile adjacente válido mais próximo.

#### Scenario: Jogador tenta atravessar parede
- **WHEN** jogador está em um tile aberto tentando mover para um tile marcado como parede
- **THEN** movimento é cancelado e jogador permanece no tile atual sem alteração de posição.

### Requirement: Colisão deve respeitar limites do mundo (world bounds)
O sistema SHALL impedir que o jogador saia dos limites definidos pelo grid, bloqueando movimentos que tentariam posicionar o jogador fora da área 320x180 pixels.

#### Scenario: Jogador tenta sair à esquerda do mapa
- **WHEN** jogador está no tile mais ocidental (coluna 0) e pressiona "esquerda"
- **THEN** movimento é cancelado e jogador permanece na borda oeste, sem posição negativa ou fora de bounds.

### Requirement: Colisão deve ser determinística por frame
O sistema SHALL processar colisões uma vez por frame baseado no estado do tile atual antes da movimentação proposta, garantindo que resultado seja consistente entre execuções com mesma entrada e layout.

#### Scenario: Mesma entrada produz mesmo resultado de colisão
- **WHEN** jogador tenta mover para o mesmo tile alvo em frames consecutivos com layout idêntico
- **THEN** sistema aceita ou rejeita movimento da mesma forma em cada frame, sem variação aleatória.

### Requirement: Colisão deve permitir movimento reverso através de paredes removidas
O sistema SHALL tratar colisões como estado do tile atual - se um tile deixa de ser parede (ex: destruído), jogador pode mover para ele imediatamente no próximo turno de movimentação válido.

#### Scenario: Paredes dinâmicas permitem nova entrada
- **WHEN** tile que era parede é marcado como não-sólido antes da próxima tentativa de movimento
- **THEN** jogador pode entrar nesse tile normalmente, sem necessidade de "reset" ou estado residual anterior.
