# Spec Delta: coverage-improvement

## Purpose

Aumentar a cobertura de testes unitários em `src/core/` e `src/data/` para >= 90% de linhas cobertas, focando em casos de borda do grid (limites 0,0 até 19,10), colisões ortogonais, conversões pixel/tile e caminhos de erro/sucesso na desserialização.

## ADDED Requirements

### Requirement: Cobertura mínima de 90% para src/core/ e src/data/
O sistema SHALL manter >= 90% de cobertura de linhas em todos os arquivos de `src/core/` e `src/data/`. A cobertura deve ser verificada periodicamente com `cargo llvm-cov -q --lib --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)" --summary-only`.

#### Scenario: Verificação inicial de cobertura
- **WHEN** a mudança é iniciada ou após modificações em arquivos do core/data
- **THEN** executar `cargo llvm-cov -q --lib --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)" --summary-only` para obter o resumo de cobertura

#### Scenario: Adição de testes quando abaixo da meta
- **WHEN** a cobertura de um arquivo específico está abaixo de 90%
- **THEN** adicionar novos casos de teste focados nas linhas não cobertas, usando `cargo llvm-cov -q --lib --text <arquivo.rs> | grep -B 2 -A 2 "0|"` para identificar as linhas descobertas

### Requirement: Casos de borda do grid devem ser testados
O sistema SHALL incluir testes que cubram os limites exatos do mundo em coordenadas de tile (de 0,0 até WORLD_WIDTH_TILES-1=19 e WORLD_HEIGHT_TILES-1=10).

#### Scenario: Limite superior esquerdo (0, 0)
- **WHEN** o jogador está na posição pixel (0, 0) ou equivalente em tiles (0, 0)
- **THEN** todas as operações de movimento devem funcionar corretamente sem causar panics ou comportamentos indefinidos

#### Scenario: Limite inferior direito (19, 10)
- **WHEN** o jogador está na posição pixel máxima válida do mundo ((319, 175))
- **THEN** tentativas de movimento para fora dos bounds devem ser bloqueadas corretamente

#### Scenario: Movimento entre tiles adjacentes nos limites
- **WHEN** o jogador tenta mover-se entre dois tiles adjacentes próximos a um limite do mundo
- **THEN** o sistema deve calcular corretamente as novas coordenadas e verificar colisão com paredes/bounds

### Requirement: Colisões ortogonais devem ser testadas em todas as direções
O sistema SHALL incluir testes para cada direção cardinal (North, South, East, West) cobrindo cenários de sucesso e falha.

#### Scenario: Movimento norte bem-sucedido sem parede
- **WHEN** o jogador tenta mover-se na direção North e não há parede no tile destino
- **THEN** o movimento deve ser permitido e a posição atualizada corretamente (Y diminui em coordenadas de imagem)

#### Scenario: Movimento sul bem-sucedido sem parede
- **WHEN** o jogador tenta mover-se na direção South e não há parede no tile destino
- **THEN** o movimento deve ser permitido e a posição atualizada corretamente (Y aumenta em coordenadas de imagem)

#### Scenario: Movimento leste bem-sucedido sem parede
- **WHEN** o jogador tenta mover-se na direção East e não há parede no tile destino
- **THEN** o movimento deve ser permitido e a posição atualizada corretamente (X aumenta)

#### Scenario: Movimento oeste bem-sucedido sem parede
- **WHEN** o jogador tenta mover-se na direção West e não há parede no tile destino
- **THEN** o movimento deve ser permitido e a posição atualizada corretamente (X diminui)

### Requirement: Conversão pixel/tile deve cobrir casos de arredondamento
O sistema SHALL testar as funções `pixel_to_tile` e `tile_to_pixel` com diversos valores que exercitem diferentes comportamentos de floor division.

#### Scenario: Arredondamento para baixo em coordenadas intermediárias
- **WHEN** a posição pixel está no meio do tile (ex: 8, 8) ou próximo ao limite inferior (15, 15)
- **THEN** `pixel_to_tile` deve retornar o índice de tile correto usando floor division

#### Scenario: Posição exatamente na linha entre tiles
- **WHEN** a posição pixel está exatamente em um boundary do grid (ex: 16, 0 ou 0, 16)
- **THEN** `pixel_to_tile` deve retornar o índice de tile correto para coordenadas exatas

#### Scenario: Conversão inversa tile/pixel
- **WHEN** são fornecidos índices válidos de tiles (ex: (5, 7))
- **THEN** `tile_to_pixel` deve converter corretamente para as coordenadas pixel do canto superior esquerdo do tile ((80, 112) para o exemplo acima)

### Requirement: Desserialização JSON deve cobrir caminhos de erro e sucesso
O sistema SHALL testar a função `load_tile_defs` com diversos formatos de entrada inválidos além dos casos básicos.

#### Scenario: Arquivo JSON válido simples
- **WHEN** um arquivo contém uma lista válida de objetos TileDef (ex: [{"kind": "floor", ...}])
- **THEN** `load_tile_defs` deve desserializar corretamente e retornar o vetor com os tiles definidos

#### Scenario: JSON inválido - sintaxe quebrada
- **WHEN** um arquivo contém texto que não é JSON válido (ex: `{invalid json}`)
- **THEN** `load_tile_defs` deve retornar um erro descrevendo a falha de desserialização

#### Scenario: Array vazio no JSON
- **WHEN** o conteúdo do arquivo é uma lista vazia `[]`
- **THEN** `load_tile_defs` deve retornar um vetor vazio sem erros

#### Scenario: Objeto único em vez de array
- **WHEN** o conteúdo do arquivo é um objeto `{...}` em vez de um array `[...]`
- **THEN** a desserialização para Vec<TileDef> deve falhar com erro apropriado

### Requirement: Casos de borda na deserialização devem ser testados
O sistema SHALL incluir testes que cubram valores extremos ou inválidos nos campos do TileDef.

#### Scenario: Campo kind vazio ou nulo
- **WHEN** um objeto JSON tem `"kind": ""` ou omite o campo `kind`
- **THEN** a desserialização deve lidar adequadamente (seja criando um Tile com kind vazio ou retornando erro, dependendo da semântica)

#### Scenario: Campo is_wall fora do esperado
- **WHEN** o valor de `is_wall` não é booleano válido no JSON
- **THEN** a desserialização deve falhar adequadamente (serde normalmente converte "true"/"false" para bool, mas valores estranhos devem causar erro)

#### Scenario: Campo sprite_index nulo ou ausente
- **WHEN** o objeto omite `sprite_index` ou tem `"sprite_index": null`
- **THEN** a desserialização deve lidar com Option<u8> corretamente (None para ausência, Some(valor) quando presente)
