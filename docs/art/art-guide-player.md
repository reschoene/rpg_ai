# Guia de Arte: Personagem (Aventureiro Iniciante)

Diretrizes de geração no **PixelLab** e especificações de spritesheet para integração no Macroquad (`src/platform/render.rs`).

## 1. Configurações no PixelLab
* **Canvas Size:** `24×24` pixels (mantendo o corpo dentro de `16×24` centralizado para dar folga aos braços durante a caminhada).
* **Hitbox no Core (`src/core/`):** `16×16` pixels na base dos pés (o renderizador desenha o sprite com offset de `y - 8`).
* **Perspective:** `3/4 top-down RPG view` (visão clássica de RPG 16-bit).
* **Outline:** `1px dark outline` (destaca o personagem contra o verde da grama).
* **Shading:** `Basic` ou `Medium` (mantém o rosto legível em baixa resolução).

## 2. Prompts do Personagem

### Frente (`Down` - Base/Idle)
```text
16-bit RPG pixel art sprite, young novice adventurer, short brown hair, simple cream linen tunic, leather belt, small brown travel backpack, dark trousers, sturdy brown boots, 3/4 top-down RPG perspective, clean 1px dark outline, vibrant daylight colors, solid white background
```

### Lado (`Right` - Caminhada)
```text
16-bit RPG pixel art sprite, young novice adventurer, side profile facing right, walking pose, short brown hair, simple cream linen tunic, leather belt, small brown travel backpack, dark trousers, sturdy brown boots, 3/4 top-down RPG perspective, clean 1px dark outline, vibrant daylight colors, solid white background
```
*(Nota: No Macroquad, use `flip_x: true` nesse sprite para gerar a direção `Left` automaticamente).*

### Costas (`Up` - Caminhada)
```text
16-bit RPG pixel art sprite, young novice adventurer, back view walking away, short brown hair, simple cream linen tunic, small brown travel backpack clearly visible, dark trousers, sturdy brown boots, 3/4 top-down RPG perspective, clean 1px dark outline, vibrant daylight colors, solid white background
```

## 3. Organização do Spritesheet (`assets/sprites/player.png`)
Grade uniforme de **4 colunas × 4 linhas** (`96×96` pixels, células de `24×24`):

* **Linha 0 (North):** `[Parado, Passo Esq, Parado, Passo Dir]` *(frente para a câmera)*
* **Linha 1 (South):** `[Parado, Passo Esq, Parado, Passo Dir]` *(caminhando em direção à câmera)*
* **Linha 2 (West):** `[Parado, Passo Esq, Parado, Passo Dir]` *(frente para a esquerda)*
* **Linha 3 (East):** `[Parado, Passo Esq, Parado, Passo Dir]` *(frente para a direita)*

**Nota:** No Macroquad, o enum `Direction` mapeia diretamente: `North=0`, `South=1`, `West=2`, `East=3`. A animação cicla entre colunas `[idle, step1, idle, step2]` quando o player está se movendo.
