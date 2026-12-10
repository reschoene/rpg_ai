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

    /// Verifica se evento ocorre com probabilidade dada em percentual (0..=100).
    pub fn chance(&mut self, percent: u8) -> bool {
        if percent == 0 {
            return false;
        }
        if percent >= 100 {
            return true;
        }
        let roll = u64::from(self.next_u32());
        let threshold = (u64::from(percent) * (u64::from(u32::MAX) + 1)) / 100;
        roll < threshold
    }

    /// Cria novo SeededRng usando seed aleatório do sistema para runtime.
    pub fn new() -> Self {
        Self(ChaCha8Rng::seed_from_u64(rand::random::<u64>()))
    }
}

impl Default for SeededRng {
    fn default() -> Self {
        Self::new()
    }
}
