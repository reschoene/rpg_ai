# Design: Upgrade de Assets Gráficos para RPG 2D Pixel Art

## Context

Vê-se em `proposal.md - Why` a necessidade de alinhar os assets gráficos atuais com as especificações dos guias de arte. O projeto atual possui spritesheets com dimensões incorretas que impedem renderização adequada e animação completa nas quatro direções (North/South/West/East).

## Goals / Non-Goals

**Goals:**
- Atualizar `assets/sprites/player.png` para grade 4x4 (`96x96`) com células de `24x24` px
- Expandir `assets/sprites/tileset.png` para suportar tiles adicionais além dos 6 originais
- Relaxar validação em `src/platform/sprites.rs` para aceitar qualquer dimensão múltipla de 16px
- Atualizar mapeamento de direções no enum `Direction` (North=0, South=1, West=2, East=3)
- Criar placeholders PNG corretos seguindo as especificações

**Non-Goals:**
- Não modificar lógica de colisão ou estado em `src/core/`
- Não alterar estrutura do grid ou tilegrid em `src/data/`
- Não adicionar novas dependências externas além das já existentes (Rust + macroquad 0.4.14)

## Decisions

### 1. Player Spritesheet: Grade 4x4 com Offset de Centralização e Base

**Decisão:** Usar grade uniforme de `96x96` pixels dividida em 4 colunas × 4 linhas, cada célula medindo `24x24` pixels. O renderizador aplica offset de `(-4.0, -8.0)` pixels nas coordenadas `(x, y)` para centralizar horizontalmente `(24 - 16) / 2` e alinhar os pés na base da hitbox `16x16`.

**Racional:** Esta abordagem segue as especificações oficiais em `docs/art/art-guide-player.md`. A grade 4x4 permite todas as combinações de direção e estado (idle/step), enquanto o offset `(-4.0, -8.0)` garante que a hitbox permaneça perfeitamente centralizada na grade de tile sem deslocamento visual lateral ou vertical.

**Alternativas Consideradas:**
- *Grade 2x2 com células maiores*: Rejeitado porque não suporta animação completa em todas as direções simultaneamente.
- *Apenas offset vertical (`0.0, -8.0`)*: Rejeitado porque deslocaria o sprite `24x24` 4 pixels para a direita em relação ao tile `16x16`.

### 2. Tileset: Validação Dinâmica e Grade Expansível

**Decisão:** Remover trava fixa em `sprites.rs` que exigia exatamente `32x16` pixels. Em vez disso, validar estritamente que largura e altura sejam múltiplas de 16 pixels: `(w as u32) >= 16 && (h as u32) >= 16 && (w as u32) % 16 == 0 && (h as u32) % 16 == 0`, calculando colunas dinamicamente via `cols = (texture.width() / 16.0) as u32`.

**Racional:** Esta abordagem permite o tileset crescer conforme novos tiles são adicionados, mantendo compatibilidade com assets de diferentes tamanhos enquanto preserva a consistência da grade 16x16 fundamental ao projeto.

**Alternativas Consideradas:**
- *Manter trava fixa em 32x16*: Rejeitado porque limita o crescimento do tileset e impede uso de tiles adicionais definidos em `tiles.json`.
- *Validar apenas `>= 16.0` sem módulo `% 16 == 0`*: Rejeitado porque aceitaria texturas com dimensões quebradas e desalinharia o recorte de `source`.

### 3. Mapeamento de Direções: North/South/West/East

**Decisão:** Manter ordem atual no enum `Direction` (North=0, South=1, West=2, East=3) e mapear linhas do spritesheet conforme esta ordem: Linha 0 = North, Linha 1 = South, Linha 2 = West, Linha 3 = East.

**Racional:** Esta ordem é consistente com o enum `Direction` existente em `src/core/`, evitando mapeamentos extras e simplificando o cálculo da linha no spritesheet.

### 4. Animação de Caminhada: Frame Cycling na Camada Platform

**Decisão:** Usar sequência `[idle, step1, idle, step2]` (colunas `0..4`) no spritesheet. Para manter `src/core/` inalterado, a camada `platform` controla um estado visual local de animação (`AnimState` armazenando `last_pos: (f32, f32)` e `timer: f32`): quando `(player.x, player.y) != last_pos`, acumula `dt` para ciclar entre as colunas `0, 1, 2, 3`; quando parado, reseta `timer = 0.0` e exibe a coluna `0` (`idle`).

**Racional:** Isola completamente o estado puramente cosmético da animação dentro da *Imperative Shell* (`platform`), preservando o determinismo e os testes unitários do *Functional Core* sem adicionar campos desnecessários em `WorldState`.

### 5. Estrutura de Dados para Tiles: IDs Base Expandidos

**Decisão:** Manter estrutura atual em `tiles.json` mas expandir lista de tiles base para incluir todos os tipos definidos no guia de arte (grama lisa, grama com flores, estrada de terra, transição terra/grama, rocha/montanha sólida, pedra/placa).

**Racional:** A estrutura JSON existente é simples e compatível com `serde`. Expandir a lista permite mapeamento direto entre IDs numéricos e tipos de tile sem necessidade de lookup complexo.

## Risks / Trade-offs

### [Risk] Placeholders PNG podem não refletir arte final
→ **Mitigação:** Documentar claramente que placeholders são apenas para desenvolvimento; substituir por arte real antes do release.

### [Risk] Validação relaxada pode aceitar assets corrompidos
→ **Mitigação:** Manter verificação de `FilterMode::Nearest` em todos os casos e fallback seguro para retângulos coloridos quando textura falha.

### [Risk] Offset visual inconsistente entre resoluções
→ **Mitigação:** Aplicar o offset `(-4.0, -8.0)` em coordenadas virtuais do mundo (`480x270`) antes da projeção da câmera, garantindo alinhamento pixel-perfect em qualquer escala de janela.

### [Trade-off] Grade expansível vs performance
→ **Decisão Aceita:** O custo computacional de calcular `cols = width / 16.0` é insignificante comparado ao benefício de flexibilidade no tileset.
