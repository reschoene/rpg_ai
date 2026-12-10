# Proposal: code-quality Refactoring Initiative

## Why

O código em `src/core/`, `src/data/` e `src/platform/` precisa de refatoração interna para melhorar qualidade, legibilidade e manutenibilidade sem alterar comportamento externo. Durante a exploração foram identificadas oportunidades concretas: debug code (file I/O) que deve ser removido antes do deploy, loops imperativos substituídos por iterators idiomáticos Rust, duplicações eliminadas, `.unwrap()` perigosos corrigidos, docstrings adicionadas conforme AGENTS.md exige, e split de arquivos próximos ao limite de 200 linhas.

## What Changes

- **Remoção de código morto:** Eliminar debug file I/O em `WorldState::tick()` que escreve logs para `/tmp/rpg_debug.log`
- **Refatoração idiomática Rust:** Substituir match expansos por combinators (`and_then`, iterators) onde apropriado; extrair funções auxiliares privadas pequenas e coesas
- **Eliminação de duplicações:** Consolidar lógica repetida em `input.rs` (poll_commands vs read_movement_input); simplificar lógicas condicionais redundantes
- **Correção de unsafe patterns:** Substituir `.unwrap()` desnecessários por safe error handling; clamps explícitos onde overflow é possível mas improvável
- **Adição de documentação:** Docstrings concisas (`///`) em todos os itens públicos conforme AGENTS.md exige
- **Organização modular:** Split `grid/world.rs` (196 lines) em submódulos internos para manter <200 linhas por arquivo

## Capabilities

### New Capabilities

None - this is a pure code quality refactor with no new system behavior. The change improves internal implementation without modifying external contracts or requirements.
