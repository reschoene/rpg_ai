# Tasks

## 1. Dados e parser do mapa

- [x] 1.1 Criar `assets/data/map.json` com `width: 30`, `height: 17`, `spawn: { "x", "y" }` em tile livre e `grid` de `510` itens (`0` = floor, `1` = wall, com parede interna)
- [x] 1.2 Criar `src/data/map.rs` (e exportar `pub mod map;`) com `SpawnPoint`, `MapData` e `pub fn parse_map(raw: &str) -> Result<MapData, String>` validando `width > 0`, `height > 0`, contagem `width × height`, IDs `0 | 1` e `spawn` dentro do mapa em tile `0`
- [x] 1.3 Criar `src/data/map_tests.rs` linkado em `src/data/map.rs`, cobrindo mapa válido, JSON inválido, dimensão `0`, contagem errada, tile desconhecido e `spawn` fora dos limites ou em parede

## 2. Grid e colisão no core

- [x] 2.1 Atualizar `src/core/grid/tile_grid.rs` para construir o grid a partir de `width`, `height` e tiles validados, sem constantes fixas
- [x] 2.2 Atualizar `src/core/grid/collision.rs` e o *setup* de testes (preservando todas as *assertions*) para usar `width`/`height` dinâmicos do grid
- [x] 2.3 Posicionar o jogador na inicialização usando `spawn` (`x`, `y` em tiles) no mesmo referencial pixel/tile já usado por `collision.rs`

## 3. Entrada e renderização

- [x] 3.1 Ler `assets/data/map.json` em `src/main.rs` com `std::fs::read_to_string`, chamar `parse_map(&raw)` e passar o mapa validado para inicializar `WorldState`
- [x] 3.2 Atualizar `src/platform/render.rs` para percorrer `width` e `height` do grid em `&WorldState` e desenhar retângulos distintos para piso (`0`) e parede (`1`)

## 4. Validação final e cobertura

- [x] 4.1 Rodar `cargo clippy --all-targets -- -D warnings && cargo test`
- [x] 4.2 Rodar `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only` e confirmar >= 90% em `src/core/` e `src/data/`

## ✅ Validação Final
- **Comentários não-doc:** Nenhum encontrado (auditado com grep)
- **Clippy + testes:** Todos os 88 testes passam, sem warnings
- **Cobertura total:** ~93% em `src/core/` e `src/data/`
