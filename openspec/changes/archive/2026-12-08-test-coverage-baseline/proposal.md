# Proposal: test-coverage-baseline

## Why

O projeto tem blocos `#[cfg(test)]` inline em arquivos de produção (`src/core/grid/world.rs`, `src/core/grid/collision.rs`, `src/data/tiles.rs`). Isso viola a regra de separação de testes e dificulta manutenção. Além disso, a cobertura atual está abaixo do requisito de >= 90% para `src/core/` e `src/data/`.

## What Changes

- Extrair todos os blocos `#[cfg(test)]` inline para arquivos irmãos dedicados `<modulo>_tests.rs` (maximo 250 linhas cada).
- Manter arquivos de produção estritamente abaixo de 200 linhas sem testes inline.
- Aumentar cobertura unitária em módulos com <90% cobertos, focando em casos de borda e caminhos de erro/sucesso.

## Capabilities

### New Capabilities

- **test-extraction**: Extrair testes inline para arquivos dedicados `*_tests.rs` nos módulos `grid/world`, `grid/collision` e `data/tiles`.
- **coverage-improvement**: Adicionar testes unitários focados em casos de borda, colisões ortogonais, conversão pixel/tile e desserialização JSON.

## Impact

Arquivos afetados:
- `src/core/grid/world.rs`: extrair ~100+ linhas de testes para `world_tests.rs`
- `src/core/grid/collision.rs`: extrair ~50+ linhas de testes para `collision_tests.rs`
- `src/data/tiles.rs`: extrair ~20+ linhas de testes para `tiles_tests.rs`

Criar:
- `src/core/grid/world_tests.rs` (max 250 linhas)
- `src/core/grid/collision_tests.rs` (max 250 linhas)
- `src/data/tiles_tests.rs` (max 250 linhas)
