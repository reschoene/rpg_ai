# Project Rules: RPG Pixel Art (Rust + Macroquad)

## 0. Agent Execution Rules
- **Stop-on-Success Rule:** Once a command succeeds (`exit code 0`), **DO NOT** run it again "to double-check" or "confirm". Immediately proceed to the next step or answer the user.
- **Retry Limit on Failure:** If a command fails or times out (`exit code != 0`), you may retry at most **2 times** with a different approach. If it still fails, stop and report the error to the user.

## 1. Tech Stack & Invariants
- **Stack:** Rust + `macroquad` 0.4.14 + `serde` + `serde_json`.
- **Pixel Art:** Virtual resolution `320x180`, tile size `16x16` px. Always apply `FilterMode::Nearest` on all textures.
- **Validation:** Run `cargo clippy --all-targets -- -D warnings && cargo test` before marking any task `[x]`. Never run `cargo run` without `timeout 5s` (GUI window blocks terminal).
- **Coverage Gate:** Maintain >= 90% line coverage on `src/core/` and `src/data/`. Do NOT use `grep`, `awk`, pipes, `--` test filters, `cargo llvm-cov report`, or invented flags. Use ONLY these two commands verbatim:
  1. **Overall % summary:**
     `cargo llvm-cov -q --lib --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)" --summary-only`
  2. **Line-by-line inspection** (outputs all production files; lines prefixed with `0|` are uncovered):
     `cargo llvm-cov -q --lib --text --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)"`

## 2. Context Engineering & File Size Limits (Strict)
- **Hard Line Limit & Test Separation:**
  - Every production `.rs` file **MUST stay under 200 lines** and contain **NO inline `#[cfg(test)]` blocks**.
  - Unit tests **MUST live in dedicated sibling files** named `<module>_tests.rs` (max 250 lines), linked at the bottom of `<module>.rs` via:
    `#[cfg(test)] #[path = "<module>_tests.rs"] mod <module>_tests;`
- **Auto-Split Rule:** If editing a file would push it over its line limit (200 lines for production, 250 lines for tests), split it into cohesive submodules inside its directory (e.g., `src/core/combat/calc.rs`, `src/core/combat/effects.rs`) BEFORE adding new code.
- **Data-Driven Design:** Never hardcode item lists, enemy stats, dialogue trees, or map layouts in `.rs` files. Store them in `assets/data/*.json` and deserialize with `serde`.
- **Minimal Context Reads:** Only read the specific module file(s) required for the current `tasks.md` item. Never dump entire directories or unrelated modules.
- **Meaningful Assertions:** Every `#[test]` function MUST contain at least one explicit assertion (`assert!`, `assert_eq!`, `assert_ne!`, or `matches!`) verifying return values or state changes. Tests that only call functions without asserting outcomes are forbidden.

## 3. Decoupled Architecture
- `src/core/`: Pure deterministic game logic (grid, stats, combat, inventory, quests). **FORBIDDEN to import `macroquad`**. Every public function must have unit tests.
- `src/data/`: JSON deserialization (`serde_json`) and asset validation.
- `src/render/`: Thin rendering, camera, sprites, and input layer (the **ONLY** layer allowed to import `macroquad`).
- **No Engine Mocks:** Never create wrapper traits or monkey-patches to mock `macroquad` or `render::*` input functions. Keep `render/` thin and test only pure logic/math helpers that accept resolved input values as parameters.
- `src/lib.rs` exports `pub mod core; pub mod data; pub mod render;`. `src/main.rs` imports from `rpg_ai::*` (never re-declare `mod` in `main.rs` or add `dead_code` attributes).

## 4. Idiomatic Rust & Agent Style
- **Idiomatic Rust:** Use pattern matching (`match`, `if let`), `Option`/`Result` combinators (`?`, `map`, `and_then`), iterators over manual index loops, and `#[derive(Debug, Clone, PartialEq)]` on domain types.
- **Zero Clippy Warnings:** Keep code strictly compliant with `cargo clippy`.
- **YAGNI & KISS:** Implement strictly what is requested in the current `spec.md`. Favor flat `struct`s, `enum`s, and explicit IDs (`u32` or `String` keys) over generic traits, complex lifetimes, or `Rc<RefCell<>>`.
- **Safe Error Handling:** Never use `.unwrap()` or `.expect()` in runtime/loading paths; propagate `Result` or fallback safely.

## 5. Macroquad & Bug Isolation Rules
- **Camera2D Y-Axis (Strict):** `Camera2D::from_display_rect` is **FORBIDDEN** (it flips the Y-axis). Always use `Camera2D { target: vec2(160.0, 90.0), zoom: vec2(2.0 / 320.0, 2.0 / 180.0), ..Default::default() }`.
- **Bug Isolation:** If `cargo test` passes in `src/core/`, **DO NOT** touch `src/core/`. Fix the bug strictly in `src/render/`.
