# Guia de Arte: Mapa (Planície Inicial)

Diretrizes de geração no **PixelLab** e mapeamento de IDs para o `map.json` e `tileset.png` no Macroquad (`320×176` resolução interna, tiles `16×16`).

## 1. Configurações no PixelLab
* **Canvas Size:** `16×16` pixels para tiles de chão e bordas; `32×32` pixels para árvores e props maiores.
* **Perspective:** `Top-down RPG tileset` (ortogonal para encaixar na grade sem distorção).
* **Outline:** `No outline` nos tiles de chão (evita linhas de grade visíveis) e `1px dark outline` apenas em props sólidos (árvores, placas, pedras).
* **Paleta:** Estilo 16-bit diurno, vibrante e com respiro visual (grama verde-esmeralda/claro, terra ocre/marrom claro, rocha marrom-acinzentada).

## 2. Prompts do Cenário

### Grama Base (`Seamless` / Repetível - `16×16`)
```text
16-bit RPG pixel art top-down tileset, vibrant lush green grass tile, seamless repeating texture, soft warm daylight palette, minimal noise, clean pixel clusters, no outline
```

### Variação de Grama (Flores / Tufos - `16×16`)
```text
16-bit RPG pixel art top-down tile, lush green grass with tiny white and yellow wildflowers, soft warm daylight palette, seamless grass background, clean pixel art
```

### Estrada de Terra Batida (`16×16`)
```text
16-bit RPG pixel art top-down tileset, warm light brown dirt path tile, subtle pebbles, soft edges transitioning into vibrant green grass, 16-bit SNES RPG aesthetic, no outline
```

### Encosta de Montanha / Barranco (`16×16`)
```text
16-bit RPG pixel art top-down tileset, rocky brown cliff wall with vibrant green grass top edge, natural mountain border for RPG field, clean 16-bit shading, daylight palette
```

### Árvore Frondosa (Prop `2×2` tiles = `32×32`)
```text
16-bit RPG pixel art top-down game asset, round lush green oak tree, thick brown trunk, soft drop shadow at the base, vibrant daylight colors, clean 1px dark outline, isolated on white background
```

### Props de Ambientação (Pedra e Placa de Madeira - `16×16`)
```text
16-bit RPG pixel art top-down game assets, small wooden signpost and mossy grey boulder, vibrant daylight colors, clean 1px dark outline, isolated on white background
```

## 3. Organização do Tileset (`assets/sprites/tileset.png`)
Mapeamento numérico padrão para o `map.json` (`src/data/`):

| ID | Tile / Asset | Tamanho | Colisão (`solid`) |
| :--- | :--- | :--- | :--- |
| `0` | Grama lisa (base) | `16×16` | `false` |
| `1` | Grama com flores/tufos | `16×16` | `false` |
| `2` | Estrada de terra (centro) | `16×16` | `false` |
| `3` | Bordas de transição terra/grama | `16×16` | `false` |
| `4` | Parede de rocha / montanha | `16×16` | `true` |
| `5` | Placa de madeira / Pedra | `16×16` | `true` |
| `6` | Árvore (ocupando 2×2 tiles) | `32×32` | `true` (apenas nos 2 tiles da base/tronco) |
