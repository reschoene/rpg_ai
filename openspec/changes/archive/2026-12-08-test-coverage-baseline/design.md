# Design: test-coverage-baseline

## Context

Esta mudança visa reorganizar a estrutura de testes do projeto, seguindo as regras estabelecidas no `AGENTS.md`: arquivos de produção devem ter estritamente menos de 200 linhas e NUNCA conter blocos `#[cfg(test)]` inline. Todos os testes unitários devem residir em arquivos irmaos `<modulo>_tests.rs` (maximo 250 linhas).

Atualmente, existem três locais com testes inline:
- `src/core/grid/world.rs`: ~100+ linhas de testes no final do arquivo
- `src/core/grid/collision.rs`: ~50+ linhas de testes  
- `src/data/tiles.rs`: ~20+ linhas de testes

## Goals / Non-Goals

**Goals:**
- Extrair todos os blocos `#[cfg(test)]` para arquivos dedicados `<modulo>_tests.rs`
- Manter separação clara entre código e teste, facilitando manutenção e revisão por pares
- Aumentar cobertura unitária em módulos com <90% cobertos
- Estabelecer base sólida para futuras expansões de testes

**Non-Goals:**
- Alterar comportamento funcional do jogo (apenas reorganização)
- Refatorar assinaturas públicas ou arquitetura (isso será feito na próxima mudança)
- Criar mocks ou testes para `src/render/` ou `src/main.rs`
- Adicionar novas dependências de teste

## Decisions

### Estrutura de Arquivos

**Decisão:** Manter a estrutura atual com submódulos no mesmo diretório.

**Racional:** O projeto já usa uma organização plana em `src/core/grid/`. Criar arquivos irmaos mantém a simplicidade e evita profundidades desnecessárias na árvore de diretórios.

**Alternativas Consideradas:**
1. Mover todos os testes para um único arquivo por módulo (ex: `grid/tests.rs`) - **Rejeitado**: dificulta navegação e manutenção modular
2. Criar subdiretório `tests/` dentro de cada módulo - **Rejeitado**: adiciona complexidade desnecessária

### Limite de Linhas

**Decisão:** Manter limites estritos: 199 linhas max para produção, 250 lines max para testes.

**Racional:** Estes limites garantem que arquivos permaneçam legíveis e fáceis de revisar. Se um bloco de teste exceder 250 linhas, será dividido em submódulos temáticos (ex: `world_tests/bounds.rs`, `world_tests/conversion.rs`).

### Nomeação dos Arquivos

**Decisão:** Usar padrão `<modulo>_tests.rs` onde `<modulo>` é o nome do módulo Rust.

**Racional:** Este padrão é consistente com convenções da comunidade Rust e claramente indica que o arquivo contém testes para um módulo específico.

### Ordem de Implementação

**Decisão:** Processar módulos na seguinte ordem:
1. `src/data/tiles.rs` (menor, mais simples)
2. `src/core/grid/world.rs` (médio, lógica de grid puro)
3. `src/core/grid/collision.rs` (complexo, depende do world e player)

**Racional:** Começar com o módulo menor reduz risco inicial. O collision é processado por último pois pode depender dos outros módulos após a extração.

### Verificação de Cobertura

**Decisão:** Usar `cargo llvm-cov -q --lib --ignore-filename-regex "(render|main\.rs|.*_tests\.rs)"` para medir cobertura.

**Racional:** Este comando exclui automaticamente render, main.rs e arquivos `_tests.rs`, focando apenas na lógica de domínio em core/data. A regex ignora corretamente os novos arquivos de teste durante a medição inicial.

## Risks / Trade-offs

### Risco: Perda acidental de testes durante extração

**Mitigação:** Sempre ler o bloco `#[cfg(test)]` completo antes de mover, manter todas as assertões e imports originais intactos. Testar imediatamente após cada arquivo movido com `cargo test`.

### Risco: Arquivo excedendo limite de 250 linhas

**Mitigação:** Se um módulo tiver muitos testes (>250 lines), dividir em submódulos temáticos dentro do mesmo diretório (ex: `world_tests/bounds.rs`, `world_tests/conversion.rs`). Manter cada arquivo abaixo do limite.

### Risco: Testes quebrando após extração por mudança de contexto

**Mitigação:** Os blocos `#[cfg(test)]` são auto-contidos e não dependem de código fora deles (exceto imports explícitos). Após mover, os testes devem continuar funcionando sem alterações lógicas. Sempre rodar `cargo test` imediatamente após cada arquivo movido.

### Trade-off: Mais arquivos para manter vs. melhor organização

**Consideração:** Criar 3 novos arquivos aumenta o número de arquivos no projeto mas melhora a manutenibilidade e clareza da separação entre código e teste. O benefício supera o custo adicional de manutenção.
