# Tasks

## 1. Remove Debug Code and Dead Logic

- [ ] 1.1 Remove debug file I/O from `WorldState::tick()` in `src/core/world.rs` (lines 71-81) and verify with `cargo clippy --all-targets -- -D warnings && cargo test`
- [ ] 1.2 Remove unused calls to `GridWorld::pixel_to_tile()` that discard results in `src/core/world.rs`

## 2. Split Large Files and Clean Unsafe Patterns

- [ ] 2.1 Extract coordinate conversion functions (`pixel_to_tile`, `tile_to_pixel`) from `src/core/grid/world.rs` into internal submodule `src/core/grid/coords.rs`, preserving `pub use` re-exports in `world.rs` so existing callers and `*_tests.rs` remain untouched (verify with `wc -l src/core/grid/*.rs`)
- [ ] 2.2 Replace unnecessary `.unwrap()` calls in production code (`src/core/` and `src/data/`) with safe error handling, direct casts, or explicit guards

## 3. Refactor Loops and Eliminate Duplication

- [ ] 3.1 Extract private helper `fn read_key_state()` in `src/platform/input.rs` to consolidate keyboard reading logic shared by `poll_commands()` and `read_movement_input()`
- [ ] 3.2 Simplify tile-drawing iteration in `src/platform/render.rs` using clean iterator chains (`.for_each(...)` or `iter().enumerate()`, avoiding `.map().for_each()`)

## 4. Add Concise Docstrings to Public Items

- [ ] 4.1 Add single-line English docstrings (`///`) to public structs, enums, variants, and functions in `src/core/command.rs`, `src/core/event.rs`, and `src/core/grid/collision.rs`
- [ ] 4.2 Add single-line English docstrings (`///`) to public items in `src/platform/render.rs` and `src/data/tiles.rs`

## 5. Integration & Coverage Verification

- [ ] 5.1 Run `cargo clippy --all-targets -- -D warnings && cargo test` and confirm all 59 tests pass with zero modifications to `*_tests.rs` (`git status`)
- [ ] 5.2 Verify >= 90% coverage on core and data: `cargo llvm-cov -q --lib --ignore-filename-regex "(platform|main\.rs|.*_tests\.rs)" --summary-only`
