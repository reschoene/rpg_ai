# Proposal: viewport-480x270

## Why

O viewport virtual atual (320x180) é pequeno para o conteúdo planejado do RPG. Aumentar para 480x270 oferece mais espaço de jogo sem alterar tiles ou escala da janela, melhorando a legibilidade e experiência visual mantendo o estilo pixel art ortogonal.

## What Changes

- **Viewport virtual**: 320x180 → 480x270 px
- **Grid visível**: 20x11 tiles (320x176) → 30x16 tiles (480x256), com margem vertical de 14px
- **Escala da janela**: Mantém 960x540 (escala inteira 2x sobre o viewport virtual)

## Capabilities

### New Capabilities

- `viewport-dimensions`: Define e gerencia as dimensões do viewport virtual (30x16 tiles de 16px), conversão coordenadas tela→mundo, e margens verticais.

## Impact

Arquivos afetados:
- `src/platform/camera.rs` — Atualiza constantes de viewport e funções de conversão
- `AGENTS.md`, `README.md` — Atualiza referências a dimensões do viewport