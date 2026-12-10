# Design: code-quality Refactoring Implementation Strategy

## Context

See [proposal.md](../proposal.md) - Why. This change refactors internal implementation in `src/core/`, `src/data/` and `src/platform/` to improve quality, readability and maintainability without altering external behavior or breaking existing tests (59 passing tests serve as safety net).

Current state from exploration:
- **Coverage:** 91.77% line coverage on core modules (above 90% minimum) ✓
- **Clippy:** Zero warnings ✓  
- **Test status:** All 59 unit tests pass ✓
- **File sizes:** Most files well under 200-line limit; `grid/world.rs` at 196 lines needs split

## Goals / Non-Goals

**Goals:**
- Remove debug code (file I/O to `/tmp/rpg_debug.log`) from production paths
- Replace imperative loops with idiomatic Rust iterators (`map`, `filter`, `and_then`)
- Eliminate duplicated input reading logic in `input.rs`
- Add concise docstrings (`///`) to all public items per AGENTS.md requirements
- Split `grid/world.rs` into submodules when approaching 200-line limit
- Replace unnecessary `.unwrap()` calls with safe error handling or fallbacks

**Non-Goals:**
- No changes to public API signatures (struct/enum names, parameters, return types)
- No modification of existing test files (`*_tests.rs`) - they are read-only contracts
- No behavioral changes that would require spec updates
- No new features beyond code quality improvements

## Decisions

### Decision 1: Preserve Public Signatures Strictly

**Rationale:** The polish is strictly internal refactoring. Changing public APIs would break existing callers in `platform/` and potentially downstream systems. Tests depend on current behavior.

**Alternatives Considered:**
- *Option A (chosen):* Keep all `pub struct`, `pub enum`, `pub fn` signatures unchanged; only refactor internals, add docstrings, extract private helper functions.
- *Option B:* Allow signature changes for "simplification" - rejected as it violates the polish scope and risks breaking tests.

### Decision 2: Split grid/world.rs into Submodules

**Rationale:** `grid/world.rs` is at 196 lines (87% of limit). To maintain <200 lines per file, split coordinate conversion logic (`pixel_to_tile`, `tile_to_pixel`) and bounds utilities into a new internal submodule.

**Proposed Structure:**
```
src/core/grid/
├── world.rs          # GridWorld struct + core grid operations (get/set tile)
├── collision.rs      # Player movement, direction enum (existing)
└── coords.rs         # NEW: pixel_to_tile, tile_to_pixel conversions
```

**Alternatives Considered:**
- *Option A (chosen):* Extract coordinate conversion functions to `coords.rs` internal module.
- *Option B:* Keep all in one file and accept being near limit - rejected as it violates the 200-line hard limit rule from AGENTS.md.

### Decision 3: Remove Debug File I/O Before Any Deployment

**Rationale:** The debug logging to `/tmp/rpg_debug.log` is clearly temporary code that should never reach production. It leaks player position data and creates unnecessary filesystem operations during every tick.

**Implementation Approach:**
- Extract the file writing logic into a private function or remove it entirely from `WorldState::tick()`
- Keep only pure simulation: update elapsed_time, process commands via try_move(), emit events

### Decision 4: Use Iterator Combinators Over Match Expansion

**Rationale:** The current implementation in `world.rs` uses an expanded match for command processing. While correct, Rust idioms prefer iterators with combinators (`and_then`, `filter_map`) when possible - this reduces boilerplate and improves readability.

**Example Transformation:**
```rust
// Before (match expansion):
for &command in commands {
    match command {
        Command::MoveNorth => { ... },
        Command::MoveSouth => { ... },
        // etc...
    }
}

// After (iterator with and_then):
commands.iter()
    .filter_map(|&cmd| cmd.try_execute(&mut self))  // where try_execute handles each command type
    .collect()
```

**Trade-off:** The match expansion is actually clearer for simple enums. We'll keep it if readability suffers, but extract the per-command logic into private helper methods to reduce nesting depth and duplication.

### Decision 5: Consolidate Input Reading Logic in input.rs

**Rationale:** Both `poll_commands()` and `read_movement_input()` read keyboard state identically (WASD + arrow keys). Duplicating this violates DRY principle and creates maintenance burden if key bindings change.

**Proposed Structure:**
```rust
// Private helper:
fn _read_key_state() -> KeyState { /* reads all 4 directions */ }

pub fn poll_commands() -> Vec<Command> { 
    let state = _read_key_state(); 
    // convert to commands...
}

pub fn read_movement_input() -> Option<Direction> {
    let state = _read_key_state();
    // extract direction from same state
}
```

### Decision 6: Add Docstrings Concisely Per AGENTS.md

**Rationale:** The project rules require `///` docstrings on all public items. Currently many functions lack documentation, which reduces discoverability and IDE support.

**Style Guide (from exploration):**
- Single-line docstring per item (not verbose multi-paragraph)
- Format: `<brief description of what this function/struct does>`
- Example: `/// Converte coordenadas pixel para tile index via floor division.`

## Risks / Trade-offs

### [Risk] Splitting grid/world.rs May Break Internal References

**Mitigation:** All internal references use fully qualified paths (`crate::core::grid::world::GridWorld`) or relative imports. When splitting, update all callers to import from the correct submodule. Re-run `cargo test` after each split to verify no regressions (59 tests must still pass).

### [Risk] Removing Debug Code May Hide Future Bugs

**Mitigation:** The debug code writes to `/tmp/rpg_debug.log` - clearly marked as temporary. If debugging is needed again, add logging via proper channels (e.g., `env_logger`, or a dedicated debug mode flag in future). Never reintroduce file I/O without explicit intent and documentation.

### [Risk] Iterator Refactoring May Be Less Readable for Simple Cases

**Mitigation:** Use iterators only when they improve clarity. For simple command dispatch, keep the match but extract per-command logic into private methods like `fn handle_north(&mut self) -> Option<GameEvent>`. This reduces nesting while maintaining readability.

### [Risk] Adding Docstrings Increases Line Count Near Limit

**Mitigation:** Keep docstrings concise (1-2 lines max). If a file approaches 200 lines after adding docs, split it first - then add documentation to the smaller files where line count is less constrained.

## Migration Plan

This change has no migration path since it's purely internal refactoring:
1. **Phase 1:** Remove debug code and consolidate input logic (lowest risk)
2. **Phase 2:** Add docstrings across all public items  
3. **Phase 3:** Split `grid/world.rs` into submodules if needed

**Rollback Strategy:** If any phase breaks tests, revert that specific file change using git blame to identify the exact commit. Since we preserve public signatures, most callers will continue working - only internal implementation changes need rollback.

## Open Questions

None at this time. The exploration identified clear opportunities with well-defined approaches for each.
