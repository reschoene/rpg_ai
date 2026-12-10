use crate::core::rng::SeededRng;

#[test]
fn test_from_seed_is_deterministic() {
    let mut rng_a = SeededRng::from_seed(42);
    let mut rng_b = SeededRng::from_seed(42);

    assert_eq!(rng_a.next_u32(), rng_b.next_u32());
    assert_eq!(rng_a.next_u32(), rng_b.next_u32());
}

#[test]
fn test_chance_boundary_values() {
    let mut rng = SeededRng::from_seed(123);

    assert!(!rng.chance(0));
    assert!(rng.chance(100));
}

#[test]
fn test_chance_intermediate_is_deterministic() {
    let mut rng_a = SeededRng::from_seed(99);
    let mut rng_b = SeededRng::from_seed(99);

    assert_eq!(rng_a.chance(50), rng_b.chance(50));
}

#[test]
fn test_new_and_default_construct_valid_rng() {
    let mut rng_new = SeededRng::new();
    let mut rng_default = SeededRng::default();

    let _ = rng_new.next_u32();
    let _ = rng_default.next_u32();
    assert!(rng_new.chance(100));
    assert!(!rng_default.chance(0));
}
