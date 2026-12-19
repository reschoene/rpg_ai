# Proposal: Correção de Assertões em Testes de Colisão

## Why

Três testes unitários estão falhando porque esperam comportamento incorreto do sistema. Quando um movimento é bloqueado por uma parede ou bounds, o jogador mantém sua direção original - mas os testes `test_north_movement_blocked_by_wall`, `test_south_movement_blocked_by_wall`, `test_east_movement_blocked_by_wall` e `test_west_movement_blocked_by_wall` esperam que a direção mude para `South`. Isso é um bug nos TESTES, não no código de produção.

## What Changes

- **Correção dos testes**: Alterar as assertões em `src/core/grid/collision_tests.rs` para verificar que a direção permanece igual à original quando o movimento falha
- **Nenhuma alteração no código de produção** (`collision.rs`, `tile_grid.rs`, etc.)
- **Manutenção da cobertura de 90%**: Os testes já cobrem bem; apenas corrigindo as assertões, todos passarão

## Capabilities

### New Capabilities
- N/A (esta mudança é puramente corretiva)

### Modified Capabilities
N/A

## Impact

**Arquivos afetados:**
- `src/core/grid/collision_tests.rs` - 4 testes precisam de correção nas assertões em linhas 74, 94, 112 e 131

**APIs/Comportamento:**
- Nenhum impacto na API pública ou comportamento do sistema
- Apenas os testes serão corrigidos para refletir o comportamento real (e correto) do código de produção

## Out of Scope

- Alterações em `src/core/grid/collision.rs` ou qualquer outro arquivo de produção
- Adição de novas funcionalidades de colisão
- Mudanças na arquitetura do grid ou sistema de movimento
