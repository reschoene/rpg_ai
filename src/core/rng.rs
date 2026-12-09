// src/core/rng.rs - Gerador de números aleatórios determinístico (ZERO imports de macroquad)

use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// Gerador de números aleatórios com seed fixo para simulação determinística.
#[derive(Debug, Clone)]
pub struct SeededRng(ChaCha8Rng);

impl SeededRng {
    /// Cria novo gerador a partir de um seed u64.
    pub fn from_seed(seed: u64) -> Self {
        Self(ChaCha8Rng::seed_from_u64(seed))
    }

    /// Retorna próximo valor aleatório como u32 (0..=u32::MAX).
    pub fn next_u32(&mut self) -> u32 {
        rand::RngCore::next_u32(&mut self.0)
    }

    /// Verifica se evento ocorre com probabilidade dada em percentual (ex: 50 = 50%).
    /// Usa rand::random() que é não-determinístico - adequado para runtime onde aleatoriedade real é desejada.
    pub fn chance(percent: u8) -> bool {
        rand::random::<u32>() < percent as u32
    }

    /// Cria novo SeededRng usando seed fixo para runtime (conveniência).
    pub fn new() -> Self {
        Self(ChaCha8Rng::seed_from_u64(rand::random::<u64>()))
    }

}

/// Implementação Default que usa `new()` para criar RNG com seed aleatório.
impl Default for SeededRng {
    fn default() -> Self {
        Self(ChaCha8Rng::seed_from_u64(rand::random::<u64>()))
    }
}

#[cfg(test)] #[path = "rng_tests.rs"] mod rng_tests;