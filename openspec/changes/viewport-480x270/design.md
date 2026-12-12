# Design: viewport-480x270

## Context

O projeto atual utiliza um viewport virtual de 320×180 px com grid de 20×11 tiles (16px cada). A proposta visa aumentar para 480×256 px mantendo o mesmo tamanho de tile e escala da janela. Ver `proposal.md` - Why para motivação completa.

## Goals / Non-Goals

**Goals:**
- Atualizar viewport virtual de 320×180 → 480×256 px (30×16 tiles)
- Manter margem vertical interna de 14px dentro do viewport
- Preservar escala da janela em 960×540 (2x sobre o viewport virtual)
- Atualizar referências hardcoded em `src/platform/camera.rs`, `AGENTS.md` e `README.md`

**Non-Goals:**
- Adicionar câmera com follow do jogador ou IA de inimigos
- Carregar layouts de mapa de JSON externo neste change
- Implementar sprites, combates ou sistemas adicionais
- Alterar comportamento da conversão pixel→tile além das dimensões atualizadas

## Decisions

### 1. Grid Dimensions Update
**Decision**: Substituir hardcoded `320/180` e `20/11` por constantes de viewport (`VIEWPORT_WIDTH=480`, `VIEWPORT_HEIGHT=256`, `TILE_COUNT_X=30`, `TILE_COUNT_Y=16`).

**Rationale**: Facilita manutenção futura se as dimensões precisarem mudar novamente. Mantém consistência com o estilo pixel art ortogonal do projeto.

**Alternatives Considered:**
- Manter hardcoded valores: mais propenso a erros de inconsistência, difícil refatorar depois
- Usar configuração externa (JSON): adiciona complexidade desnecessária para uma mudança simples de viewport

### 2. Camera Target Centering
**Decision**: Centralizar o camera target em `vec2(240.0, 136.0)` (metade do novo viewport: 480/2=240, 256+14)/2≈135 arredondado).

**Rationale**: Mantém consistência com o comportamento anterior de centralização enquanto acomoda a margem vertical interna. O valor Y considera que parte da altura do viewport é destinada à margem superior.

### 3. Zoom Calculation
**Decision**: Calcular zoom como `vec2(1.0/480.0, 1.0/256.0)` para mapear diretamente o viewport virtual na janela escalada.

**Rationale**: Simplifica conversões de coordenadas e evita distorção quando a janela tem escala inteira (960×540 = 2x sobre 480×270).

### 4. File Changes
**Decision**: Modificar apenas `src/platform/camera.rs` para as novas dimensões, atualizar documentação em `AGENTS.md` e `README.md`.

**Rationale**: Minimiza impacto de mudança - a lógica do core permanece intacta (sem importar macroquad), seguindo o princípio Functional Core, Imperative Shell.

## Risks / Trade-offs

### [Risk] Testes existentes podem falhar devido a hardcoded 320/180
→ **Mitigation**: Atualizar setup de testes que hardcodam viewport antigo antes da implementação (ver `tasks.md`). Manter >=90% cobertura em `src/core/` e `src/data/`.

### [Risk] Distorção visual se zoom não for recalculado corretamente
→ **Mitigation**: Usar cálculo explícito de zoom baseado nas novas dimensões, preservando a relação pixel-to-pixel entre viewport e janela escalada.
