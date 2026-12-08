# RPG AI — 2D Pixel Art RPG in Rust (Built with Local AI & SDD)

Prova de conceito (POC) de um **RPG 2D Pixel Art determinístico** desenvolvido em **Rust**, utilizando um fluxo de **Spec-Driven Development (SDD)** conduzido 100% localmente por uma LLM de 9B parâmetros (**Qwen 3.5 9B**).

---

## 🎯 Objetivos do Projeto

1. **Arquitetura Determinística e Modular:** Separar completamente as regras puras do jogo (`src/core/`) da camada de renderização/input (`src/render/`), garantindo testes unitários rápidos, determinísticos e livres de dependências gráficas.
2. **Engenharia de Contexto para Modelos Locais:** Estruturar arquivos pequenos (< 200 linhas de produção, testes isolados em `*_tests.rs`), orientados a dados (`assets/data/*.json`) e especificações formais para maximizar a precisão de agentes de código locais rodando em hardware de consumo (8 GB VRAM).

---

## 🛠️ Stack & Ferramentas

* **Linguagem:** Rust (Edition 2021)
* **Engine 2D:** [Macroquad](https://macroquad.rs) `0.4.14` (resolução virtual `320x180`, grid `16x16` px, escala inteira `960x540`)
* **Serialização:** `serde` + `serde_json`
* **Qualidade, Linter & Cobertura:** `cargo clippy --all-targets -- -D warnings`, `cargo test` e `cargo-llvm-cov` (meta >= 90% em `core/` e `data/`)
* **Workflow SDD:** [OpenSpec](https://openspec.dev) (`proposal` → `specs` → `design` → `tasks` → `archive`)
* **Agente & LLM Local:** [OpenCode](https://opencode.ai) + [Ollama](https://ollama.com) (`qwen3.5:9b`, contexto `96K`, KV Cache `q8_0`)

---

## 📂 Arquitetura do Código

```text
rpg_v0/
├── AGENTS.md                  # Invariantes técnicos, limites de linhas, cobertura e regras de arquitetura
├── Cargo.toml                 # Dependências enxutas e perfis de compilação rápida
├── openspec/                  # Especificações formais (SDD), config.yaml e histórico de mudanças
├── assets/
│   ├── data/                  # Catálogos e definições estáticas em JSON (tiles, itens, mapas)
│   └── sprites/               # Spritesheets pixel art (16x16 px)
└── src/
    ├── lib.rs                 # Exportação pública dos módulos para testes e binário
    ├── main.rs                # Loop principal da janela Macroquad (960x540 -> 320x180)
    ├── state.rs               # Estado raiz conectando lógica, dados e renderização
    ├── core/                  # Domínio puro e determinístico (ZERO imports de macroquad)
    │   └── grid/              # Grid 20x11, conversão pixel/tile, colisão ortogonal e *_tests.rs
    ├── data/                  # Desserialização, validação JSON via serde e *_tests.rs
    └── render/                # Câmera 2D, desenho pixel art e captura de input (WASD / Setas)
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
* **Controles:** `W A S D` ou **Setas direcionais** para movimentação ortogonal no grid.

### Rodar Testes, Linter e Cobertura
```bash
# Lint e testes unitários
cargo clippy --all-targets -- -D warnings && cargo test

# Resumo de cobertura (>= 90% em core/ e data/)
cargo llvm-cov -q --lib --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)" --summary-only

# Relatório visual interativo em HTML
cargo llvm-cov --lib --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)" --html --open
```

---

## 📋 Roadmap (SDD / OpenSpec)

- [x] **`grid-movement`:** World grid determinístico (`20x11` tiles de `16x16` px), movimentação ortogonal do jogador, colisão com paredes/limites e renderização placeholder.
- [ ] **`test-coverage-baseline`:** Extração de testes unitários para arquivos irmãos (`*_tests.rs`) e cobertura de linhas >= 90% em `src/core/` e `src/data/`.
- [ ] **`core-polish`:** Polimento interno (docstrings concisas, iteradores idiomáticos e zero `.unwrap()`) preservando contratos e testes.
- [ ] **`map-loader`:** Carregamento de mapas e layouts de fases a partir de `assets/data/*.json`.
- [ ] **`pixel-sprites`:** Substituição dos placeholders por spritesheets `16x16` com `FilterMode::Nearest` e animações direcionais.
- [ ] **`turn-combat`:** Sistema determinístico de atributos, turnos e combate no `src/core/`.
- [ ] **`inventory-dialogue`:** Inventário baseado em dados e árvore de diálogos com NPCs.
