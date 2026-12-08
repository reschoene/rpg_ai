# Spec Delta: test-extraction

## Purpose

Extrair blocos `#[cfg(test)]` inline de arquivos de produção para arquivos irmãos dedicados `<modulo>_tests.rs`, mantendo a separação entre código e testes.

## ADDED Requirements

### Requirement: Testes devem residir em arquivos irmaos dedicados
O sistema SHALL extrair todos os blocos `#[cfg(test)]` existentes dos seguintes módulos para seus respectivos arquivos de teste:
- `src/core/grid/world.rs` -> `world_tests.rs` (maximo 250 linhas)
- `src/core/grid/collision.rs` -> `collision_tests.rs` (maximo 250 linhas)  
- `src/data/tiles.rs` -> `tiles_tests.rs` (maximo 250 linhas)

#### Scenario: Extração de testes inline do world.rs
- **WHEN** o arquivo `world.rs` contém um bloco `#[cfg(test)]` com mais de 100 linhas
- **THEN** os testes devem ser movidos para um novo arquivo irmao `world_tests.rs`

#### Scenario: Extração de testes inline do collision.rs
- **WHEN** o arquivo `collision.rs` contém um bloco `#[cfg(test)]` com mais de 50 linhas
- **THEN** os testes devem ser movidos para um novo arquivo irmao `collision_tests.rs`

#### Scenario: Extração de testes inline do tiles.rs
- **WHEN** o arquivo `tiles.rs` contém um bloco `#[cfg(test)]` existente
- **THEN** os testes devem ser movidos para um novo arquivo irmao `tiles_tests.rs`

### Requirement: Arquivos de produção devem permanecer abaixo de 200 linhas
O sistema SHALL remover todos os blocos `#[cfg(test)]` dos arquivos de produção após a extração, garantindo que cada `.rs` em `src/core/` e `src/data/` tenha estritamente menos de 200 linhas.

#### Scenario: Limpeza do world.rs
- **WHEN** o bloco de testes é removido de `world.rs`
- **THEN** o arquivo deve ter no maximo 199 linhas, sem qualquer código marcado com `#[cfg(test)]`

#### Scenario: Limpeza do collision.rs
- **WHEN** o bloco de testes é removido de `collision.rs`
- **THEN** o arquivo deve ter no maximo 199 linhas, sem qualquer código marcado com `#[cfg(test)]`

#### Scenario: Limpeza do tiles.rs
- **WHEN** o bloco de testes é removido de `tiles.rs`
- **THEN** o arquivo deve ter no maximo 199 linhas, sem qualquer código marcado com `#[cfg(test)]`

### Requirement: Arquivos de teste devem respeitar limite de 250 linhas
O sistema SHALL garantir que cada arquivo `<modulo>_tests.rs` tenha no maximo 250 linhas. Se um bloco de testes exceder este limite, ele deve ser dividido em submódulos coesivos dentro do mesmo diretório (ex: `world_tests/grid_boundary.rs`, `world_tests/conversion.rs`).

#### Scenario: Divisão de arquivo grande
- **WHEN** os testes extraídos teriam mais de 250 linhas no único arquivo
- **THEN** o bloco deve ser dividido em submódulos temáticos dentro do mesmo diretório, mantendo a coesão funcional

### Requirement: Testes devem manter comportamento existente
O sistema SHALL preservar todos os comportamentos testados após a extração. Cada teste movido para `<modulo>_tests.rs` deve continuar passando na suíte de testes completa.

#### Scenario: Preservação de assertões
- **WHEN** um bloco `#[cfg(test)]` é movido para seu arquivo irmao dedicado
- **THEN** todas as assertões e verificações dentro do bloco devem permanecer intactas, sem modificações lógicas

### Requirement: Linkagem via mod cfg test
O sistema SHALL adicionar a declaração `#[cfg(test)] mod <modulo>_tests;` no final de cada arquivo de produção correspondente para habilitar os testes apenas em modo teste.

#### Scenario: Habilitação condicional de testes
- **WHEN** o projeto executa `cargo test` ou compila com feature "test"
- **THEN** a declaração `#[cfg(test)] mod world_tests;` deve ser adicionada ao final de `world.rs`, importando os testes do arquivo irmao

#### Scenario: Desabilitação em modo produção
- **WHEN** o projeto executa `cargo build --release` ou sem feature "test"
- **THEN** os módulos de teste não devem ser compilados, mantendo a compilação rápida e limpa
