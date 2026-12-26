# RPG AI — 2D Top-Down Action RPG in Rust (Built with Local AI & SDD)

Prova de conceito (POC) de um **Action RPG 2D Pixel Art (Top-Down) em tempo real** desenvolvido em **Rust**, utilizando um fluxo de **Spec-Driven Development (SDD)** conduzido 100% localmente por uma LLM de 9B parâmetros (**JackOD-9B-Coder**, derivado de Qwen 3.5 9B).

---

## 🎯 Objetivos do Projeto

1. **Action RPG 2D Fluido e Original:** Construir um RPG 2D top-down com movimentação ágil, combate em tempo real baseado em atributos (velocidade de ataque, tempo de conjuração, *cooldowns*, números flutuantes de dano) e aleatoriedade controlada (críticos, esquiva e *drops*).
2. **Arquitetura *Functional Core, Imperative Shell*:** Isolar completamente a simulação e as regras do jogo (`src/core/`) da camada de entrada/renderização (`src/platform/`), garantindo testes unitários ultrarrápidos sem dependências gráficas.
3. **Engenharia de Contexto para Modelos Locais:** Estruturar arquivos pequenos (< 200 linhas de produção, testes isolados em `*_tests.rs`), orientados a dados (`assets/data/*.json`), base de conhecimento local offline (`docs/macroquad/`) e especificações formais para maximizar a precisão de agentes de código locais rodando em hardware de consumo (8 GB VRAM).

---

## 🏛️ Decisão Arquitetural: *Functional Core, Imperative Shell*

O projeto adota o padrão **Functional Core, Imperative Shell** (também conhecido como *Model-View-Update* / *Simulation vs. Presentation Layer*) em vez de arquiteturas baseadas em herança, ECS complexo ou Hexagonal clássica com *Ports & Adapters* dinâmicos (`dyn Trait`).

### Por que essa arquitetura foi escolhida?
* **Testabilidade em Tempo Real sem Janela Gráfica:** O núcleo (`src/core/`) avança o tempo via `world.tick(dt, commands)` e emite eventos puros (`Vec<GameEvent>`). Isso permite simular segundos inteiros de combate, *cooldowns* e IA de inimigos dentro do `cargo test` em milissegundos, mantendo **>= 90% de cobertura** sem abrir janela do Macroquad.
* **Desacoplamento de Escala (`16` Lógico vs. `32×32` Visual):** O `src/core/` opera em unidades lógicas puras (`1` tile = `16×16` unidades), enquanto o `src/platform/` aplica `RENDER_SCALE = 2.0` na renderização, exibindo tiles `32×32` px e sprites `48×48` px sem acoplar testes unitários à resolução de tela.
* **Aleatoriedade Reproduzível (`SeededRng`):** O combate utiliza gerador de números aleatórios com *seed* injetada no estado do mundo — garantindo imprevisibilidade real durante o gameplay e determinismo absoluto nos testes automatizados.
* **Separação Estrita de Responsabilidades:** A leitura de teclado/mouse (`platform/input.rs`) apenas traduz hardware em intenções puras (`Command`), enquanto o renderizador (`platform/render.rs` + `sprites.rs`) apenas lê o estado imutável e gerencia o estado visual local de animação.
* **Otimização para LLMs Locais (JackOD-9B-Coder):** Evita o *boilerplate* de injeção de dependência, `Arc<Mutex<>>` e *lifetimes* complexos da Arquitetura Hexagonal tradicional, reduzindo o consumo de janela de contexto e prevenindo erros de *borrow checker* gerados pelo agente.

---

## 📐 Especificações Visuais, Câmera e Mundo

| Camada / Elemento | Dimensão em Tiles / Grid | Dimensão em Pixels | Papel na Arquitetura |
| :--- | :--- | :--- | :--- |
| **Unidade Lógica (`src/core/`)** | `1×1` célula | **`16×16` unidades** | Simulação pura, colisão, *spawn* e testes unitários determinísticos. |
| **Mundo / Mapa (`map.json`)** | **`30×17` tiles** (`510` tiles) | `480×272` lógico → **`960×544` px visuais** | Dimensão total da fase atual (`RENDER_SCALE = 2.0`). |
| **Viewport / Câmera (`camera.rs`)** | **`20×11.25` tiles visíveis** | **`640×360` px virtuais** | Lente que acompanha o jogador com *pixel snap* e *clamp* nas bordas do mapa. |
| **Janela / Monitor (`main.rs`)** | — | `960×540` (janela) / `1920×1080` (tela cheia) | Escala inteira exata de **`3×`** em `1920×1080` (`FilterMode::Nearest`). |
| **Tileset (`tileset.png`)** | Grade **`8×8`** (`64` tiles) | **`256×256` px** (`32×32` por tile) | Atlas de terreno/objetos mapeado via `assets/data/tiles.json` (IDs `0..=8`). |
| **Spritesheet (`player.png`)** | Grade **`4×4`** (`16` frames) | **`192×192` px** (`48×48` por frame) | `4` direções (linhas) × `4` frames de caminhada (colunas). |

---

## 🛠️ Stack & Ferramentas

* **Linguagem:** Rust (Edition 2024)
* **Engine 2D:** [Macroquad](https://macroquad.rs) `0.4.14` (viewport virtual `640×360`, tiles visuais `32×32` px, escala `3×` em `1920×1080`, `FilterMode::Nearest`)
* **Serialização & RNG:** `serde`, `serde_json`, `rand` e `rand_chacha`
* **Qualidade, Linter & Cobertura:** `cargo clippy --all-targets -- -D warnings`, `cargo test` e `cargo-llvm-cov` (meta >= 90% em `core/` e `data/`)
* **Workflow SDD:** [OpenSpec](https://openspec.dev) (`proposal` → `specs` → `design` → `tasks` → `archive`)
* **Agente & LLM Local:** [OpenCode](https://opencode.ai) + [Ollama](https://ollama.com) (`jackod-coder-64k` / `JackOD-9B-Coder` modo texto, contexto `64K`, reserva `qwen3.5:9b`)

---

## 📂 Arquitetura do Código

```text
rpg_v0/
├── AGENTS.md                  # Invariantes arquiteturais, limites de linhas, cobertura e regras da IA
├── Cargo.toml                 # Dependências enxutas e perfis de compilação rápida
├── docs/
│   └── macroquad/             # Base de conhecimento offline do Macroquad 0.4.14 (Progressive Disclosure)
├── openspec/                  # Especificações formais (SDD), config.yaml e histórico de mudanças
├── assets/
│   ├── data/                  # Definições estáticas em JSON (tiles.json, map.json, monstros, itens)
│   └── sprites/               # Spritesheets 32-bit pixel art (tileset.png 256x256, player.png 192x192)
└── src/
    ├── lib.rs                 # Exportação pública dos módulos para testes e binário
    ├── main.rs                # Game loop (960x540 -> 640x360): poll -> world.tick -> draw
    ├── core/                  # FUNCTIONAL CORE — Simulação pura (ZERO imports de macroquad)
    │   ├── world.rs           # Estado raiz (WorldState) e avanço de tempo tick(dt, commands)
    │   ├── command.rs         # Intenções puras do jogador (Move, BasicAttack, UseSkill)
    │   ├── event.rs           # Eventos emitidos pelo core (DamagePopup, HitEffect, EntityDied)
    │   ├── rng.rs             # Wrapper determinístico (ChaCha8Rng) para crítico, esquiva e drops
    │   ├── grid/              # Mapa 2D top-down (unidades lógicas 16x16), colisão e *_tests.rs
    │   └── combat/            # (planejado) Atributos, timers de ASPD/cast/cooldown e fórmulas de dano
    ├── data/                  # Parse de &str, validação JSON via serde e *_tests.rs (disco em main.rs)
    └── platform/              # IMPERATIVE SHELL — Única camada que importa macroquad
        ├── camera.rs          # Câmera 2D ortogonal (640x360) com follow e clamp nas bordas
        ├── input.rs           # Captura de teclado/mouse convertida em Vec<Command>
        ├── sprites.rs         # Carregamento de texturas, AnimState e desenho 32x32 / 48x48
        └── render.rs          # Desenho do mundo (lê &WorldState e aplica RENDER_SCALE = 2.0)
```

---

## 🚀 Como Executar e Testar

### Pré-requisitos (Fedora Linux)
Instale o toolchain Rust (`rustup`), as bibliotecas de desenvolvimento gráfico/áudio exigidas pelo Macroquad e a ferramenta de cobertura de testes:

```bash
sudo dnf install -y gcc gcc-c++ make pkg-config \
  libX11-devel libXi-devel mesa-libGL-devel alsa-lib-devel wayland-devel libxkbcommon-devel

curl --proto '=https' --tlsv1.2 -sSf https://rustup.rs | sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov
```

### Rodar o Jogo
```bash
cargo run
```
* **Controles:** `W A S D` ou **Setas direcionais** para movimentação 2D top-down.

### Rodar Testes, Linter e Cobertura
```bash
# Lint e testes unitários
cargo clippy --all-targets -- -D warnings && cargo test

# Resumo de cobertura (>= 90% em core/ e data/)
cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only

# Relatório visual interativo em HTML
cargo llvm-cov --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --html --open
```

---

## 📋 Roadmap (SDD / OpenSpec)

- [x] **`grid-movement`:** World grid base (`30×17` tiles em unidades lógicas `16×16`), movimentação ortogonal do jogador, colisão com limites/paredes e renderização placeholder.
- [x] **`test-coverage-baseline`:** Extração de testes unitários para arquivos irmãos (`*_tests.rs`) e cobertura de linhas >= 90% em `src/core/` e `src/data/`.
- [x] **`realtime-shell-refactor`:** Adoção explícita de *Functional Core, Imperative Shell* (`src/platform/input.rs` + `render.rs`), introdução de `Command`, `GameEvent`, `SeededRng` e `world.tick(dt, commands)`.
- [x] **`code-polish`:** Polimento interno (docstrings concisas, iteradores idiomáticos e zero `.unwrap()`) preservando contratos e testes.
- [x] **`map-loader`:** Carregamento de mapas e definições de terreno (`IDs 0..=8`) a partir de `assets/data/map.json` e `tiles.json`.
- [x] **`pixel-sprites`:** Spritesheets 32-bit (`tileset.png` `256×256` e `player.png` `192×192`) com `FilterMode::Nearest`, `RENDER_SCALE = 2.0`, câmera `640×360` seguindo o jogador e animações direcionais.
- [ ] **`add-multi-map-portals`:** Multi-mapa com portais declarativos (JSON), fade transition cinematográfico (0.2s out/in) e anti-loop espacial estrito para teleporte entre vila, floresta e caverna.
- [ ] **`realtime-combat`:** Sistema em tempo real de atributos, velocidade de ataque, conjuração, *cooldowns*, IA básica de inimigos e popups de dano.
- [ ] **`inventory-dialogue`:** Inventário, *drops* aleatórios baseados em dados e interação com NPCs.
