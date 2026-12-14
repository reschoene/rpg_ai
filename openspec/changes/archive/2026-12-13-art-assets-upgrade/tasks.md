# Tasks

## 1. Gerar Placeholders PNG e Atualizar Dados de Tile

- [x] 1.1 Criar e executar script Python temporário (usando `PIL` ou `zlib`/`struct` puro) para gerar `assets/sprites/player.png` (`96x96` px, grade 4x4 de células `24x24` com linhas `0:North, 1:South, 2:West, 3:East` e colunas `[idle, step1, idle, step2]`) e `assets/sprites/tileset.png` (`96x16` px com 6 tiles distintos de `16x16` para IDs `0-5`)
- [x] 1.2 Validar dimensões dos arquivos gerados via `file assets/sprites/player.png assets/sprites/tileset.png` (confirmando `96 x 96` e `96 x 16`)
- [x] 1.3 Atualizar `assets/data/tiles.json` para mapear os IDs base `0-5` (grama lisa `0`, grama com flores `1`, estrada de terra `2`, transição terra/grama `3`, rocha/montanha sólida `4`, pedra/placa sólida `5`), mantendo compatibilidade com `serde`

## 2. Atualizar `src/platform/sprites.rs` (Validação, Animação e Recorte 24x24)

- [x] 2.1 Relaxar validação do tileset em `SpriteAtlas::load()` para aceitar qualquer múltiplo de 16px: `(w as u32) >= 16 && (h as u32) >= 16 && (w as u32) % 16 == 0 && (h as u32) % 16 == 0`
- [x] 2.2 Atualizar validação do player em `SpriteAtlas::load()` para exigir `96.0 x 96.0` px com `FilterMode::Nearest` (mantendo fallback para `None`)
- [x] 2.3 Adicionar estado local de animação na camada `platform` (`AnimState` com `last_pos` e `timer`) para ciclar colunas `0..4` (`[idle, step1, idle, step2]`) quando `(player.x, player.y)` mudar e resetar para `0` quando parado
- [x] 2.4 Atualizar `SpriteAtlas::draw_player()` para recortar `24x24` px usando `source_x = (anim_col as f32) * 24.0` e `source_y = (dir_row as f32) * 24.0` (`North=0, South=1, West=2, East=3`), desenhando em `(x - 4.0, y - 8.0)` com `dest_size` `24x24` px (respeitando limite < 200 linhas)

## 3. Atualizar `src/platform/render.rs` (Tileset Expansível)

- [x] 3.1 Atualizar desenho de tiles para calcular dinamicamente `cols = (texture.width() / 16.0) as u32`, recortando `source_x = ((idx % cols) as f32) * 16.0` e `source_y = ((idx / cols) as f32) * 16.0`
- [x] 3.2 Garantir que o fallback para retângulos coloridos continue funcionando quando a textura for `None` ou `sprite_index` for `null` (mantendo `render.rs` < 200 linhas)

## 4. Atualizar Documentação de Arte

- [x] 4.1 Atualizar tabela de linhas em `docs/art/art-guide-player.md` para a ordem `Linha 0: North, Linha 1: South, Linha 2: West, Linha 3: East` e confirmar referências `96x96` (`24x24`)

## 5. Validação Final (Gates do `AGENTS.md`)

- [x] 5.1 Executar auditoria de comentários: `! grep -rnE --include='*.rs' '((^|[^/])//([^/!]|$)|/\*)' src/`
- [x] 5.2 Executar lint e testes: `cargo clippy --all-targets -- -D warnings && cargo test`
- [x] 5.3 Verificar cobertura >= 90%: `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main.rs|.*_tests.rs)" --summary-only` (resultado: **93,96%**)
- [x] 5.4 Executar smoke test com timeout: `timeout 5s cargo run`

**Status:** ✅ Todos os gates passaram! Mudança pronta para archive.
