# Project Rules: 2D Top-Down Action RPG (Rust + Macroquad)

## 0. Agent Execution Rules
- **Stop-on-Success Rule:** Once a command succeeds (`exit code 0`), **DO NOT** run it again "to double-check" or "confirm". Immediately proceed to the next step or answer the user.
- **Retry Limit on Failure:** If a command fails or times out (`exit code != 0`), you may retry at most **2 times** with a different approach. If it still fails, stop and report the error to the user.
- **Small Edits & Edit Recovery:** Make one small `edit` call per file turn (never combine distant edits in one call). If `edit` fails with `Could not find oldString`, **NEVER** retry the same `edit` blindly — immediately call `read` on the target lines to verify exact whitespace, or rewrite the whole file using `write` (since production files are < 200 lines).

## 0.1 Rust Skills - Mandatory Loading (OpenSpec / apply Flow)
- **Skill location:** Global skill installed at `~/.agents/skills/rust-skills` (available as `@rust-skills`). Do NOT reinstall per-project.
- **When to load:** BEFORE writing, editing, or reviewing ANY `.rs` file or `Cargo.toml`. This applies even when the user started with `/openspec-apply-change` or any other slash command. The slash command controls the PROCESS. The skill controls the CODE.
- **How to load:** Use the `skill` tool with `rust-skills`, or invoke `@rust-skills` in the prompt. Do NOT rely on auto-discovery alone — JackOD-9B often skips it when focused on OpenSpec instructions.
- **When NOT to load:** During spec / plan / tasks writing phases. Only load it at IMPLEMENTATION time, when you are about to touch `.rs` code.
- **Token budget - CRITICAL for 9B / 96k context:** The `SKILL.md` of `rust-skills` is ~10k tokens and is an INDEX, not the full rules. After loading it, read **AT MOST 2 files** from `rules/` per task. Never read `async/`, `ffi/`, `macros/`, `unsafe-advanced/`, or `tokio/` references unless the task is explicitly about that topic. This project is sync, single-loop Macroquad — Tokio / async / FFI do NOT apply.
- **Conflict resolution - PROJECT WINS:** If `rust-skills` suggests something that conflicts with this AGENTS.md, **THIS AGENTS.md WINS, always**. Examples:
    - Skill says use `thiserror` / `anyhow` -> IGNORE. This project uses plain `Result` + `?`, no extra error crates.
    - Skill says use `trait`, generics, builder, `Rc<RefCell>` -> IGNORE. See Section 4 YAGNI: plain structs / enums / free functions first.
    - Skill says add `///` doc on private items or `//` comments -> IGNORE. See Section 4: only `///` on `pub` items, zero `//` / `/* */`.
    - Skill says use `.unwrap()` in "safe" places -> IGNORE. See Section 4: zero `.unwrap()` / `.expect()` in production code.
    - Skill says split file for other reasons -> IGNORE unless it also violates the 200-line limit in Section 2.
- **Project overlay - what rust-skills does NOT know:** The generic skill does not know your architecture. Always apply BOTH: `rust-skills` for idiomatic Rust 2024 + this AGENTS.md for Functional Core / Macroquad / 200-line / comment-ban rules.

## 1. Tech Stack & Invariants
- **Genre & Perspective:** Real-time 2D Top-Down Pixel Art Action RPG (strictly 2D orthogonal — **NO isometric projection**).
- **Stack:** Rust (Edition 2024) + `macroquad` 0.4.14 + `serde` + `serde_json` + `rand` / `rand_chacha`.
- **Pixel Art & Two-Scale Architecture:**
    - `src/core/` operates in pure logical units (`1` tile = `16×16` units; current map `30×17` tiles = `480×272` logical units).
    - `src/platform/` applies `RENDER_SCALE = 2.0`, rendering **`32×32` px** visual tiles and **`48×48` px** character frames inside a **`640×360` px** virtual following camera (`3×` integer scale on `1920×1080`).
    - Always apply `FilterMode::Nearest` on all textures.
- **Validation:** Before marking any task `[x]`, run both checks verbatim (both must exit `0`):
    1. **Comment audit** (fails if any `//` non-doc comment or `/*` block comment exists in `src/`):
     `! grep -rnE --include='*.rs' '((^|[^/])//([^/!]|$)|/\*)' src/`
    2. **Lint & tests:**
     `cargo clippy --all-targets -- -D warnings && cargo test`
  Never run `cargo run` without `timeout 5s` (GUI window blocks terminal).
- **Coverage Gate:** Maintain >= 90% line coverage on `src/core/` and `src/data/`. Do NOT use `grep`, `awk`, pipes, `--` test filters, `cargo llvm-cov report`, or invented flags. Use ONLY these two commands verbatim:
    1. **Overall % summary:**
     `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only`
    2. **Line-by-line inspection** (outputs all production files; lines prefixed with `0|` are uncovered):
     `cargo llvm-cov -q --lib --text --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)"`

## 2. Context Engineering & File Size Limits (Strict)
- **Hard Line Limit & Test Separation:**
    - Every production `.rs` file **MUST stay under 200 lines** (including `///` doc comments) and contain **NO inline `#[cfg(test)]` blocks**.
    - Unit tests **MUST live in dedicated sibling files** named `<module>_tests.rs` (max 250 lines), linked at the bottom of `<module>.rs` via:
    `#[cfg(test)] #[path = "<module>_tests.rs"] mod <module>_tests;`
- **Auto-Split Rule:** If editing a file would push it over its line limit (200 lines for production, 250 lines for tests), keep `<module>.rs` as the parent module with `pub use` re-exports and move cohesive pieces into `<module>/<part>.rs` (do not create a parallel `mod.rs`) BEFORE adding new code.
- **Data-Driven Design:** Never hardcode item lists, enemy stats, skill definitions, loot tables, or map layouts in `.rs` files. Store them in `assets/data/*.json` (`tiles.json` defines IDs `0..=8` with `kind`, `is_wall`, `sprite_index`) and deserialize with `serde`.
- **Minimal Context Reads:** Only read the specific module file(s) required for the current `tasks.md` item. Never dump entire directories or unrelated modules.
- **Meaningful Assertions:** Every `#[test]` function MUST contain at least one explicit assertion (`assert!`, `assert_eq!`, `assert_ne!`, or `matches!`) verifying return values or state changes. Tests that only call functions without asserting outcomes are forbidden.
- **Test Integrity & Anti-Cheating Rule (Strict):**
    - **NEVER** weaken, bypass, or alter game logic/invariants in production code (`src/core/`, `src/data/`) merely to make a failing test pass.
    - During refactoring or polish changes, assertions in `*_tests.rs` are **read-only contracts**: never weaken or remove them; preserve `pub use` re-exports in the parent module (updating `#[path = ...]` on a module split is allowed).
    - When refactoring signatures in feature changes, preserve all existing assertions and behavioral invariants from old tests; adapt the test setup to the new API rather than diluting assertions.
    - **NEVER** delete existing test cases or replace specific `assert_eq!` checks with loose `assert!(result.is_ok())` checks.

## 3. Architecture: Functional Core, Imperative Shell
This project strictly enforces **Functional Core, Imperative Shell** (not Hexagonal `dyn Trait` ports/adapters and not ECS) to maximize unit testability, deterministic simulation with seeded RNG, and minimal context overhead for local LLMs:

- **`src/core/` (Functional Core):**
    - Pure game state (`WorldState`) and real-time simulation loop: `pub fn tick(&mut self, dt: f32, commands: &[Command]) -> Vec<GameEvent>`.
    - **FORBIDDEN to import `macroquad`**.
    - **Controlled Randomness:** All randomness (crits, hit/evasion, damage variance, loot drops) MUST use a `SeededRng` (`ChaCha8Rng`) stored inside `WorldState`. Never call `rand::thread_rng()` or `macroquad::rand` inside `core/`.
    - **Event-Driven Output:** Never trigger visuals or audio from `core/`. Emit pure `GameEvent` variants (e.g., `PlayerMoved`, `MovementBlocked`, `DamageDealt`, `EntityDefeated`) returned by `tick()`.
- **`src/data/` (Data & Validation):**
    - Parse `&str` with `serde_json` and validate invariants (`tiles.json` IDs `0..=8`, `map.json` grid & spawn); read files from disk in `src/main.rs`. **FORBIDDEN to import `macroquad`**.
- **`src/platform/` (Imperative Shell):**
    - The **ONLY** layer allowed to import `macroquad` (besides `src/main.rs`).
    - Strictly split responsibilities into dedicated submodules:
        - `src/platform/input.rs`: Polls `macroquad` keyboard/mouse and translates them into pure `Vec<Command>`. Never mutates `WorldState`.
        - `src/platform/sprites.rs`: Loads textures (`player.png` `192×192`, `tileset.png` `256×256`), manages `AnimState` visual walk cycles, and draws scaled sprites (`32×32` tiles, `48×48` player).
        - `src/platform/render.rs`: Reads `&TileGrid` / `&Player` (immutable game state) and coordinates tile/entity rendering with `RENDER_SCALE = 2.0`. Never mutates game state.
        - `src/platform/camera.rs`: Manages the `640×360` virtual orthographic following camera with pixel-snapped clamping to map bounds (`960×544` scaled).
- **`src/main.rs` (Entrypoint):**
    - Thin loop (~40 lines) orchestrating: `let cmds = platform::input::poll_commands(); world.tick(dt, &cmds); platform::render::draw(&world.grid, &world.player, &mut sprites);`.
- **No Engine Mocks:** Never create wrapper traits or monkey-patches to mock `macroquad` or `platform::*` functions.
- `src/lib.rs` exports `pub mod core; pub mod data; pub mod platform;`. `src/main.rs` imports from `rpg_ai::*` (never re-declare `mod` in `main.rs` or add `dead_code` attributes).
- **Art & Asset Guidelines (`docs/art/`):**
    - `assets/sprites/player.png`: `48×48` cells in a `4×4` grid (`192×192` px; rows: North, South, West, East), `16×16` logical core hitbox (`32×32` visual) at feet (`y * 2.0 - 22.0` render offset).
    - `assets/sprites/tileset.png`: `32×32` cells in an `8×8` grid (`256×256` px) mapped by numeric IDs `0..=8` in `assets/data/tiles.json`.

## 4. Idiomatic Rust & Agent Style
- **Strict Comment Ban (Public Rustdocs Only):** Regular line (`//`) and block (`/* */`) comments are **STRICTLY FORBIDDEN** everywhere — inside function bodies, on private items, and in `*_tests.rs` files. The **ONLY** allowed comments are single-line Rust doc comments (`///` or `//!`) placed exclusively on `pub` items (`pub fn`, `pub struct`, `pub enum`, `pub mod`, `pub const`). Never add `///` to private items, struct fields of non-public types, or test functions; avoid multi-paragraph doc comments that inflate line counts.
- **Idiomatic Rust:** Use pattern matching (`match`, `if let`), `Option`/`Result` combinators (`?`, `map`, `and_then`), iterators over manual index loops, and `#[derive(Debug, Clone, PartialEq)]` on domain types.
- **Rust 2024 Idioms (from rust-skills - apply when relevant):**
    - Use `let` chains in `if` / `while` (`if let Some(x) = a && x > 0`) instead of nested matches.
    - Use `#[unsafe(...)]` for unsafe attributes (ex: `#[unsafe(no_mangle)]`) and `unsafe extern` blocks. Never use old `#[no_mangle]` / `extern` without `unsafe`.
    - Prefer `LazyLock` / `OnceLock` over `lazy_static` / `once_cell`.
    - Accept slices (`&str`, `&[T]`) instead of `&String` / `&Vec<T>` in function parameters.
    - Prefer iterator chains (`.iter().filter_map(...)`) over manual index loops when clearer.
- **Zero Clippy Warnings:** Keep code strictly compliant with `cargo clippy`.
- **YAGNI & KISS (Concrete Limits):**
    - Implement only what the current `spec.md` asks for — no speculative bounds, future-proofing, or extra config knobs.
    - Plain `struct`s, `enum`s, and free functions first; no `trait`, generics, custom lifetimes, builder pattern, or `Rc<RefCell<>>`.
    - Avoid trivial single-use wrappers; extracting a helper is fine to keep `tick()` readable or stay under 200 lines.
    - No wrapper `struct` or `type` alias around a single primitive (`u32`, `i32`, `f32`) unless `spec.md` names it.
    - Do not widen integers (`u64`/`i64`) or add caps just to guard constants or small map sizes; use `.saturating_*()` directly.
- **Safe Error Handling (Zero Exceptions):** **NEVER** use `.unwrap()` or `.expect()` in production code (`src/core/`, `src/data/`, `src/platform/`, excluding `*_tests.rs`). Replace `.try_into().unwrap()` with `.unwrap_or(...)`, `.saturating_*()`, or `.min(...) as T`.

## 5. Macroquad & Bug Isolation Rules
- **Local Macroquad Knowledge Base:** Before writing or fixing code in `src/platform/` or `src/main.rs`, read `docs/macroquad/INDEX.md` and the specific topic file (`camera.md`, `camera_follow.md`, `textures.md`, `shapes_ui.md`, `combat_fx.md`, `input_loop.md`, or `audio.md`). Never guess Macroquad APIs or coordinate ranges.
- **Bug Isolation:** If `cargo test` passes in `src/core/`, **DO NOT** touch `src/core/`. Fix the bug strictly in `src/platform/`.