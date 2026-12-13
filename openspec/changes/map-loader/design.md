# Design: Carregador de Mapa

## Context

O jogo atual usa um grid estático hardcoded em `src/core/grid/tile_grid.rs`. A proposta introduz a capacidade de carregar um mapa persistente de `assets/data/map.json`, permitindo níveis customizáveis sem modificar código-fonte. As especificações definem os requisitos para validação e comportamento do sistema.

## Goals / Non-Goals

**Goals:**
- Carregar `width`, `height`, `spawn` e `grid` de `assets/data/map.json` (`30×17` tiles = `480×272` px) usando `serde_json`
- Validar dimensões `> 0`, contagem exata de células (`width × height`), tile IDs válidos (`0`/`1`) e `spawn` dentro dos limites em tile `0` (floor)
- Inicializar o jogador na posição `spawn` definida no JSON ao iniciar o jogo
- Integrar com colisão (`src/core/grid/collision.rs`), renderização (`src/platform/render.rs`) e limites do mundo

**Non-Goals:**
- Múltiplos mapas ou carregamento assíncrono
- Suporte a Tiled (`.tmj`) ou múltiplas camadas
- Portais, sprites ou tiles personalizados além de floor/wall básicos
- Camera follow (apenas dimensões de viewport existentes são mantidas)

## Decisions

### Estrutura do arquivo JSON

**Decisão:** Usar um único arquivo `assets/data/map.json` com estrutura plana e dimensões iniciais `width: 30`, `height: 17` (`480×272` px, cobrindo o viewport virtual `480×270`).

**Racional:** Mantém simplicidade, fecha a faixa vertical de `14` px sem mexer em `camera.rs` e acompanha o padrão já usado em `tiles.json`.

**Alternativa considerada:** Separar `spawn` em um arquivo distinto para reutilizar o mesmo layout entre níveis.
- **Rejeitado:** Adiciona I/O e complica a inicialização sem ganho no escopo atual.

### Validação e separação de módulos

**Decisão:** Ler `assets/data/map.json` do disco em `src/main.rs` e delegar parse (`&str -> Result<MapData, String>`) e validação atômica para `src/data/map.rs` (com testes em `src/data/map_tests.rs`).

**Racional:** Respeita o `AGENTS.md`, mantém `src/main.rs` enxuto, impede estado parcialmente inicializado e permite cobrir as regras de mapa no `cargo llvm-cov --lib` sem depender de filesystem.

**Alternativa considerada:** Colocar parse e validação dentro de `src/main.rs`.
- **Rejeitado:** `src/main.rs` fica fora do relatório `--lib` do `cargo llvm-cov` e infla o entrypoint.

### Integração com módulos existentes

**Decisão:** `src/data/map.rs` entrega `MapData` validado; `src/main.rs` converte esses dados para inicializar o grid em `src/core/grid/*` e posicionar o jogador em `spawn` (coordenada de tile multiplicada por `16` px no mesmo referencial já usado por `collision.rs`).

**Racional:** Mantém `src/core/` livre de `serde` e `macroquad`, enquanto `src/platform/render.rs` continua lendo apenas `&WorldState` para desenhar piso e parede.

**Alternativa considerada:** Deserializar `MapData` diretamente dentro de `WorldState`.
- **Rejeitado:** Acopla o formato de arquivo à simulação.

### Assinaturas de struct e schema

**Decisão:** Definir `SpawnPoint { pub x: u32, pub y: u32 }` e `MapData { pub width: u32, pub height: u32, pub spawn: SpawnPoint, pub grid: Vec<u8> }` derivando `Debug, Clone, PartialEq, Deserialize`, com função pública `parse_map(raw: &str) -> Result<MapData, String>`.

**Racional:** Contrato pequeno e explícito: valida `width > 0`, `height > 0`, `grid.len() == (width as usize) * (height as usize)`, todos os itens em `0 | 1` e `spawn` dentro de `width`/`height` em célula `0`.

## Risks / Trade-offs

### Risco: Validação falha em JSON malformado

**Mitigação:** Usar `serde_json::from_str` sem `.unwrap()` ou `.expect()` em código de produção, retornando `Result<MapData, String>` e tratando a falha na borda (`src/main.rs`).

### Risco: Desalinhamento entre `spawn` em tile e posição do jogador

**Mitigação:** Converter `spawn` (`x`, `y` em tiles) para pixels com a mesma referência (canto superior esquerdo vs. centro) usada em `src/core/grid/collision.rs` e cobrir o posicionamento inicial em teste unitário.

### Trade-off: Grid hardcoded vs. carregado dinamicamente

**Racional:** Substituir a inicialização fixa em `src/core/grid/tile_grid.rs` exige que colisão e renderização leiam `width` e `height` do grid carregado em vez de constantes fixas. O custo inicial é pequeno e destrava mapas de qualquer tamanho depois.
