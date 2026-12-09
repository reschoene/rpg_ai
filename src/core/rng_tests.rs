#[cfg(test)]
mod tests {
    use crate::core::rng::SeededRng;

    #[test]
    fn test_seeded_rng_deterministic() {
        // Mesmo seed deve produzir mesma sequência de números
        let mut rng1 = SeededRng::from_seed(42);
        let mut rng2 = SeededRng::from_seed(42);

        assert_eq!(rng1.next_u32(), rng2.next_u32());
    }

    #[test]
    fn test_seeded_rng_different_seeds() {
        // Seeds diferentes devem produzir sequências diferentes (primeiro valor)
        let mut rng_a = SeededRng::from_seed(42);
        let mut rng_b = SeededRng::from_seed(123);

        assert_ne!(rng_a.next_u32(), rng_b.next_u32());
    }

    #[test]
    fn test_seeded_rng_multiple_calls() {
        // Mesmo seed deve produzir mesma sequência de múltiplos valores
        let mut rng1 = SeededRng::from_seed(42);
        let mut rng2 = SeededRng::from_seed(42);

        assert_eq!(rng1.next_u32(), rng2.next_u32());
        assert_eq!(rng1.next_u32(), rng2.next_u32());
    }

    // Testes de chance são não-determinísticos (usam rand::random()) e não podem ser testados com assertions fixas.
    // A função é usada em runtime para comportamento aleatório real, sem necessidade de testes determinísticos aqui.
}
