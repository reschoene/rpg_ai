# Design

## Context

O projeto atual (`rpg_ai`) possui uma arquitetura funcional core/imperative shell: `src/core/` contém lógica pura determinística (sem `macroquad`), `src/platform/` é o shell que consome input e desenha, e `src/main.rs` orquestra o loop. O core emite eventos puros (`GameEvent`) e o shell os processa. Este design implementa um simulador headless que replica exatamente esse loop sem a GUI, adiciona invariâncias de estado puro, e introduz um feature gate `dev-tools` para exclusão em builds de release. Ver `proposal.md` para motivação.

## Goals / Non-Goals

**Goals:**
- Permitir reprodução determinística de qualquer bug de gameplay, física, portal ou RNG via JSON.
- Emitir traces JSONL estruturados frame a frame para biseccionamento e análise.
- Adicionar invariâncias de estado que falham o trace quando violadas.
- Manter `src/core/` 100% puro (sem `macroquad`, sem I/O, sem serialização direta).

**Non-Goals:**
- Alterar regras de jogo existentes (combate, inventário, IA).
- Persistir traces em arquivos ou banco de dados (apenas stdout).
- Implementar mock de `macroquad` ou traits de plataforma no core.
- Adicionar novas mecânicas de gameplay.

## Decisions

### 1. Feature gate `dev-tools` via Cargo.toml

**Decisão:** Configurar `[features] dev-tools = []` e `[[bin]] name = "simulate" path = "src/bin/simulate.rs" required-features = ["dev-tools"]`.

**Racional:** Exclui o binário de debug em builds de release, mantendo o binário como ferramenta opcional. A sintaxe `required-features` é suportada pelo Cargo em edição 2024 e evita compilação desnecessária de código de depuração.

**Alternativas consideradas:**
- `cfg(feature = "dev-tools")` em todo o código: mais verboso, mas funciona. Escolhido o binário com `required-features` para isolar a exclusão.
- Adicionar nova crate de CLI: rejeitado, pois `simulate` é binário interno, não uma ferramenta distribuída.

### 2. Invariâncias como módulo puro em `src/core/world/invariants.rs`

**Decisão:** Criar `src/core/world/invariants.rs` com `WorldInvariant`, `InvariantViolation`, e `WorldState::check_invariants()`.

**Racional:** As invariâncias são propriedade do estado do mundo, não do simulador. Ficar no core garante que qualquer código que usa `WorldState` pode validar invariâncias. A função retorna `Vec<InvariantViolation>` (coletável), nunca `Result`, para manter a separação entre "verificação" e "correção" (a correção fica no shell).

**Alternativas consideradas:**
- Adicionar invariâncias como métodos em `WorldState::tick()`: rejeitado, pois misturaria validação com simulação e tornaria o core dependente de uma política de "quebrar ou continuar".
- Usar `Result` do `tick()`: rejeitado, pois o loop atual assume sucesso e emite eventos; mudar para `Result` seria uma quebra de API maior.

### 3. DTOs de serialização nos módulos do binário

**Decisão:** Criar `SimulateScenario`, `FrameSnapshot`, e `InvariantViolationSnapshot` dentro de `src/bin/simulate.rs` (ou submodule `src/bin/simulate/serde.rs`).

**Racional:** Mantém o core livre de derives `Serialize`/`Deserialize` e campos de serialização. O binário é a única camada que precisa converter entre JSON e structs do core.

**Alternativas consideradas:**
- Adicionar derives no core: violaria a regra de zero poluição de serialização no core.
- Usar `serde_json::Value` dinamicamente: rejeitado, pois perderia tipagem forte e validação.

### 4. Loop de simulação replica `src/main.rs` exatamente

**Decisão:** O binário carrega `maps.json` e `tiles.json`, cria `WorldState` com seed, e replica o loop: `tick()` → processar `PortalTriggered` → `apply_map_transition()` → verificar invariâncias → emitir trace.

**Racional:** Garante que o simulador reproduz o comportamento do jogo exato. Qualquer divergência (ordem de eventos, tratamento de fade, etc.) seria um bug real do simulador.

**Alternativas consideradas:**
- Simular um loop simplificado: rejeitado, pois perderia comportamento real (ex: order of events em portais).
- Reutilizar um módulo de simulação no core: rejeitado, pois violaria a regra de zero I/O no core.

### 5. Invariâncias de mapa-bounce detectadas no binário, não no core

**Decisão:** O contador de transições de mapa recentes (janela de 5 frames) fica no binário, não no core.

**Racional:** É uma invariância de simulação, não de estado do mundo. O core não precisa saber sobre limites de tempo de simulação.

**Alternativas consideradas:**
- Adicionar ao core: violaria a separação de responsabilidades (o core não conhece `max_frames`).

### 6. Arquivos de teste como irmãos dedicados

**Decisão:** `invariants_tests.rs` e `simulate_tests.rs` como módulos irmãos (`#[cfg(test)] mod invariants_tests;`), sem `#[cfg(test)]` inline nos arquivos de produção.

**Racional:** Alinha com a regra do projeto de <200 linhas por arquivo de produção e <250 linhas por arquivo de teste.

## Risks / Trade-offs

[Risk] **Divergência de comportamento entre simulador e jogo real** → Mitigation: replicar exatamente o loop de `src/main.rs`, incluindo ordem de eventos e tratamento de fade. Validar com testes que comparam output do simulador contra expected frames.

[Risk] **Violations quebram o loop de simulação** → Mitigation: `check_invariants()` nunca quebra o loop; apenas coleta e emite violações no trace JSONL. O simulador continua rodando até `max_frames`.

[Risk] **Binário com `required-features` não compila em release** → Mitigation: testar `cargo build --release` sem feature e com feature. Verificar que o binário não aparece em `cargo build --release --list`.

[Risk] **DTOs de serialização poluem o core** → Mitigation: manter todos os DTOs (`SimulateScenario`, `FrameSnapshot`) dentro de `src/bin/simulate.rs`, sem importar `serde` em `src/core/`.

[Risk] **Trace JSONL muito grande para debugging** → Mitigation: incluir apenas os campos necessários (frame, elapsed_time, map_id, player_pos, player_dir, portal_blocking, events, violations). Opcional: flag `--verbose` para incluir mais detalhes no futuro.
