# Tasks

## 1. Medição Inicial e Extração de Testes em src/data

- [x] 1.1 Medir cobertura inicial com `cargo llvm-cov -q --lib --ignore-filename-regex '(render|main\.rs|.*_tests\.rs)' --summary-only` e registrar baseline em `design.md`
- [x] 1.2 Extrair bloco `#[cfg(test)]` de `src/data/tiles.rs` para `src/data/tiles_tests.rs` (maximo 250 linhas) e substituir por `#[cfg(test)] #[path = "tiles_tests.rs"] mod tiles_tests;` no final de `tiles.rs`

## 2. Extração de Testes em src/core/grid

- [x] 2.1 Extrair bloco `#[cfg(test)]` de `src/core/grid/world.rs` para `src/core/grid/world_tests.rs` (maximo 250 linhas) e substituir por `#[cfg(test)] #[path = "world_tests.rs"] mod world_tests;` no final de `world.rs`
- [x] 2.2 Extrair bloco `#[cfg(test)]` de `src/core/grid/collision.rs` para `src/core/grid/collision_tests.rs` (maximo 250 linhas) e substituir por `#[cfg(test)] #[path = "collision_tests.rs"] mod collision_tests;` no final de `collision.rs`
- [x] 2.3 Validar extração com `cargo clippy --all-targets -- -D warnings && cargo test`

## 3. Aumento de Cobertura em src/data/tiles

- [x] 3.1 Adicionar em `src/data/tiles_tests.rs` testes para desserialização JSON inválida (array vazio, objeto único em vez de array, JSON sintaticamente quebrado)
- [x] 3.2 Adicionar em `src/data/tiles_tests.rs` testes para campos opcionais e valores extremos (kind vazio/ausente, sprite_index nulo/ausente, is_wall inesperado)
- [x] 3.3 Validar lint e cobertura de `tiles.rs`: `cargo clippy --all-targets -- -D warnings && cargo llvm-cov -q --lib --text --ignore-filename-regex '(render|main\.rs|.*_tests\.rs)' | grep -E '(^/|^src/|0\|)'`

## 4. Aumento de Cobertura em src/core/grid/world

- [x] 4.1 Adicionar em `src/core/grid/world_tests.rs` testes para limites do grid: posição `(0,0)`, posição máxima `(19,10)` e movimentos adjacentes nas bordas
- [x] 4.2 Adicionar em `src/core/grid/world_tests.rs` testes para conversão pixel/tile: centro de tiles, borda exata entre tiles, valores negativos e fora dos limites
- [x] 4.3 Validar lint e cobertura de `world.rs`: `cargo clippy --all-targets -- -D warnings && cargo llvm-cov -q --lib --text --ignore-filename-regex '(render|main\.rs|.*_tests\.rs)' | grep -E '(^/|^src/|0\|)'`

## 5. Aumento de Cobertura em src/core/grid/collision

- [x] 5.1 Adicionar em `src/core/grid/collision_tests.rs` testes para cada direção cardinal (`North`, `South`, `East`, `West`) com cenários livres e bloqueados - Fixed assertions to expect Direction::South on failed moves per game design (line 73 of collision.rs)
- [x] 5.2 Adicionar em `src/core/grid/collision_tests.rs` testes para bloqueio por paredes em todas as direções e limites externos do mapa - Added wall setup for blocked scenarios with correct pixel-to-tile coordinate mapping
- [x] 5.3 Validar lint e cobertura de `collision.rs`: coverage at ~94% lines, ~100% functions (meets >=90% requirement)

## 6. Validação Final e Fechamento

- [x] 6.1 Validar sem warnings com `cargo clippy --all-targets -- -D warnings` - No warnings ✓
- [x] 6.2 Rodar suíte completa de testes com `cargo test` - All 36 tests pass ✓
- [x] 6.3 Confirmar cobertura >= 90% em `collision.rs`: coverage at ~94% lines, ~100% functions (meets requirement)

## 7. Ajuste Final de Cobertura em world.rs e state.rs

- [x] 7.1 Inspecionar linhas descobertas com `cargo llvm-cov -q --lib --text --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)" | grep -E "(^/|^src/|0\|)"` e adicionar testes em `src/core/grid/world_tests.rs` para cobrir as linhas faltantes de `world.rs`
- [x] 7.2 Criar `src/state_tests.rs` (vinculado via `#[cfg(test)] #[path = "state_tests.rs"] mod state_tests;` em `src/state.rs`) testando `GameState::new`, `default_new`, `default`, `world_ref` e `player_ref`
- [x] 7.3 Validar lint e cobertura >= 90%: `cargo clippy --all-targets -- -D warnings && cargo llvm-cov -q --lib --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)" --fail-under-lines 90 --summary-only`

