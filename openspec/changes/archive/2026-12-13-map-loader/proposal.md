# Proposal: Carregador de Mapa

## Why

O jogo precisa carregar um mapa persistente a partir de `assets/data/map.json` em vez de usar um grid estático hardcoded. Isso permite níveis customizáveis, persistência entre sessões e design flexível sem modificar código-fonte.

## What Changes

- **Novo arquivo JSON**: `assets/data/map.json` com definição do layout do mapa (width, height, spawn point, tile grid)
- **Nova função de carregamento**: Ler e deserializar o mapa em `src/main.rs` usando serde_json
- **Inicialização do jogador**: Posicionar o player no ponto de spawn definido no JSON ao iniciar o jogo
- **Atualizações de integração**: Usar width/height carregados para colisão, renderização e bounds checking

## Capabilities

### New Capabilities

- `map-loader`: Carregar um único mapa 2D top-down a partir de assets/data/map.json com grid de tiles (0=floor, 1=wall), spawn point em tile válido, validação de dimensões > 0, count exato de células e spawn dentro dos bounds em tile floor.

## Impact

- **Arquivos novos**: `assets/data/map.json`
- **Modificações**: `src/main.rs` (carregamento do mapa na inicialização)
- **Integração existente**: `src/core/grid/tile_grid.rs`, `src/platform/render.rs`, `src/core/collision.rs` usarão o grid carregado
