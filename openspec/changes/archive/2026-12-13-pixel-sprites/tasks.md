# Tasks

## 1. Generate Placeholder Spritesheets (`assets/sprites/`)

- [x] 1.1 Criar diretório `assets/sprites/` se não existir (`mkdir -p assets/sprites`).
- [x] 1.2 Gerar `assets/sprites/player.png` (`64x16` px RGBA: 4 frames de `16x16` com silhueta pixel art distinta por direção `0=North`, `1=South`, `2=West`, `3=East`) e `assets/sprites/tileset.png` (`32x16` px RGBA: `0=floor`, `1=wall`) via script Python `PIL` em `/tmp/generate_sprites.py`, validando no próprio script que as dimensões são `(64, 16)` e `(32, 16)`, e remover `/tmp/generate_sprites.py` logo após executar.

## 2. Configure Tile Sprite Indices (`assets/data/tiles.json` & `src/data/`)

- [x] 2.1 Atualizar `assets/data/tiles.json` definindo `"sprite_index": 0` para `floor`, `"sprite_index": 1` para `wall` e mantendo `"sprite_index": null` para `empty`.
- [x] 2.2 Verificar/atualizar o parser de `tiles.json` em `src/data/` para desserializar `sprite_index: Option<usize>` com `serde` (sem `.unwrap()`).
- [x] 2.3 Atualizar ou criar testes unitários no arquivo irmão `*_tests.rs` de `src/data/` verificando `floor` (`Some(0)`), `wall` (`Some(1)`) e `empty` (`None`), e rodar `cargo test`.

## 3. Create `src/platform/sprites.rs` (< 200 lines)

- [x] 3.1 Ler o guia de texturas em `docs/macroquad/` para confirmar as assinaturas de `load_texture`, `FilterMode::Nearest` e `draw_texture_ex` (NÃO copiar comentários `//` da documentação).
- [x] 3.2 Criar `src/platform/sprites.rs` (< 200 lines, zero comentários `//`) com `pub struct SpriteAtlas { pub player: Option<Texture2D>, pub tileset: Option<Texture2D> }` e `pub async fn load() -> Self` que carrega `assets/sprites/player.png` e `assets/sprites/tileset.png`, aplica `.set_filter(FilterMode::Nearest)` e valida dimensões (`64.0x16.0` e `32.0x16.0`), retornando `None` em caso de erro ou dimensão inválida sem usar `.unwrap()`.
- [x] 3.3 Implementar em `SpriteAtlas` os métodos `pub fn draw_player(&self, player: &Player)` (desenhando o frame `0..=3` conforme `player.direction` em `(player.x as f32, player.y as f32)` via `draw_texture_ex`, com fallback para retângulo vermelho `16x16`) e `pub fn draw_tile(&self, sprite_index: Option<usize>, fallback_color: Color, dest_x: f32, dest_y: f32)` (desenhando o recorte `16x16` do `tileset` quando `Some(idx)` válido, ou `draw_rectangle` com `fallback_color` caso contrário).
- [x] 3.4 Exportar `pub mod sprites;` no módulo pai de `platform` (`src/platform.rs` ou `src/platform/mod.rs`).

## 4. Integrate into `render.rs` and `main.rs`

- [x] 4.1 Ler `src/platform/render.rs` e `src/main.rs` para manter as assinaturas e o limite de linhas existentes.
- [x] 4.2 Atualizar `src/platform/render.rs` para receber `sprites: &SpriteAtlas` em `pub fn draw(world: &WorldState, events: &[GameEvent], sprites: &SpriteAtlas)` e delegar o desenho dos tiles e do jogador para `sprites.draw_tile(...)` e `sprites.draw_player(...)`.
- [x] 4.3 Atualizar `src/main.rs` (mantendo ~40 linhas) para carregar `let sprites = platform::sprites::SpriteAtlas::load().await;` antes do loop principal e passar `&sprites` para `platform::render::draw(&world, &events, &sprites)`.

## 5. Quality & Coverage Gates (`AGENTS.md`)

- [x] 5.1 Executar auditoria de comentários: `! grep -rnE --include='*.rs' '((^|[^/])//([^/!]|$)|/\*)' src/` (deve retornar exit code `0`).
- [x] 5.2 Executar linter e testes: `cargo clippy --all-targets -- -D warnings && cargo test` (deve retornar exit code `0`).
- [x] 5.3 Executar verificação de cobertura: `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only` e confirmar >= 90% em `src/core/` e `src/data/`.
- [x] 5.4 Executar smoke test rápido: `timeout 5s cargo run` para confirmar que a janela inicializa sem panic.

## Summary
All pixel sprite integration tasks completed successfully with full quality gates passing (clippy, tests, coverage >=90%).
