# Tasks

## 1. Atualizar camera.rs com novas dimensões do viewport

- [x] 1.1 Modificar `src/platform/camera.rs` para substituir hardcoded `320/180` e `20/11` por constantes de viewport (`VIEWPORT_WIDTH=480`, `VIEWPORT_HEIGHT=256`, `TILE_COUNT_X=30`, `TILE_COUNT_Y=16`)
- [x] 1.2 Atualizar função `create_camera()` para usar novo target centrado em `vec2(240.0, 136.0)` e zoom recalculado como `vec2(1.0/480.0, 1.0/256.0)`
- [x] 1.3 Atualizar função `screen_to_tile()` para usar as novas dimensões do viewport na conversão de coordenadas

## 2. Validar compilação e testes da camada camera

- [x] 2.1 Rodar `cargo clippy --all-targets -- -D warnings` para verificar que não há novos warnings em `src/platform/camera.rs`
- [x] 2.2 Executar `cargo test` para garantir que todos os testes passam após as mudanças no viewport
- [x] 2.3 Verificar cobertura de linhas com `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only` e confirmar >=90% em `src/core/` e `src/data/`

## 3. Atualizar documentação de viewport nas regras do projeto

- [x] 3.1 Modificar `AGENTS.md` para substituir referências a "virtual resolution 320x180, tile size 16x16 px (20x11 tiles = 320x176 px)" por "480x256 px (30x16 tiles = 480x256 px, leaving 14 px vertical margin)"
- [x] 3.2 Modificar `README.md` para atualizar referências ao viewport virtual de 320×180 → 480×270 (com margem) e grid de 20×11 tiles → 30×16 tiles

## 4. Verificação final de integração

- [x] 4.1 Confirmar que a janela do jogo ainda escala corretamente para 960x540 (escala inteira 2x sobre o viewport virtual)
- [x] 4.2 Validar que conversões pixel→tile funcionam nas bordas do novo viewport sem distorção visual

## Workflow follow-up

- Arquivar a mudança após revisão e validação final no projeto principal.