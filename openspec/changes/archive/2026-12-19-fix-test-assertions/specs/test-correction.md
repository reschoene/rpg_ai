# Spec Delta: Correção de Assertões em Testes de Colisão

## Purpose

Este delta especifica que o comportamento do sistema permanece inalterado - apenas as assertões dos testes estão incorretas e precisam ser corrigidas para refletir a semântica real (e correta) da implementação.

## ADDED Requirements

### Requirement: Movimento bloqueado mantém direção original
O sistema SHALL manter a direção atual do jogador quando uma tentativa de movimento é cancelada por colisão com parede ou bounds, em vez de alterar arbitrariamente a direção.

#### Scenario: Movimento norte bloqueado por parede
- **WHEN** o jogador está olhando para South e tenta mover na direção North contra uma parede
- **THEN** o movimento é cancelado E A DIREÇÃO PERMANECE COMO SOUTH (não muda)

#### Scenario: Movimento sul bloqueado por parede
- **WHEN** o jogador está olhando para North e tenta mover na direção South contra uma parede
- **THEN** o movimento é cancelado E A DIREÇÃO PERMANECE COMO NORTH (não muda)

#### Scenario: Movimento leste bloqueado por parede
- **WHEN** o jogador está olhando para West e tenta mover na direção East contra uma parede
- **THEN** o movimento é cancelado E A DIREÇÃO PERMANECE COMO WEST (não muda)

#### Scenario: Movimento oeste bloqueado por parede
- **WHEN** o jogador está olhando para East e tenta mover na direção West contra uma parede
- **THEN** o movimento é cancelado E A DIREÇÃO PERMANECE COMO EAST (não muda)

### Requirement: Bounds do mundo mantém direção original
O sistema SHALL manter a direção atual do jogador quando uma tentativa de movimento é cancelada por sair dos limites do mundo, em vez de alterar arbitrariamente a direção.

#### Scenario: Tentativa de mover para fora à esquerda
- **WHEN** o jogador está na borda oeste (x=0) e tenta mover para West
- **THEN** o movimento é cancelado E A DIREÇÃO PERMANECE COMO era antes da tentativa

#### Scenario: Tentativa de mover para fora acima do mapa
- **WHEN** o jogador está na borda norte (y=0) e tenta mover para North
- **THEN** o movimento é cancelado E A DIREÇÃO PERMANECE COMO era antes da tentativa
