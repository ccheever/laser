use exact_session_verify::canonical::{CanonicalState, ExactStateIndex as Reference};
include!("adapter/index.rs");

pub fn run() {
    let mut trace = Reference::default();
    for (i, (tag, value)) in [
        (0, 0u64),
        (0, 1 << 63),
        (0, 0),
        (0, 1 << 63),
        (1, 0),
        (1, 0),
        (0, 2),
        (0, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut digest = [0; 32];
        digest[31] = tag;
        let bytes = value.to_le_bytes();
        let state = CanonicalState {
            bytes: bytes.to_vec(),
            digest,
            opaque: vec![],
            boundary_violations: vec![],
            work_items: 0,
            work_bytes: 8,
        };
        let outcome = trace.lookup_or_insert(state, i);
        println!(
            "{}",
            serde_json::json!([digest, bytes, outcome, trace.merges(), trace.collisions()])
        );
    }
    let mut index = ExactStateIndex::default();
    let mut paged = ExactStateIndex::default();
    let mut original = Reference::default();
    let mut seed = 7u64;
    for i in 0..4096 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut digest = [0; 32];
        digest[0] = (seed >> 13) as u8 % 4;
        digest[31] = (seed >> 54) as u8 % 5;
        let state = CanonicalState {
            bytes: vec![((seed >> 32) as u8) % 31; i % 3],
            digest,
            opaque: vec![],
            boundary_violations: vec![],
            work_items: 0,
            work_bytes: i % 3,
        };
        let id = usize::MAX - i;
        let expected = original.lookup_or_insert(state.clone(), id);
        assert_eq!(
            paged.lookup_pages(state.clone(), id, 1),
            expected,
            "paged step {i}"
        );
        assert_eq!(paged.merges(), original.merges());
        assert_eq!(paged.collisions(), original.collisions());
        assert_eq!(index.lookup_or_insert(state, id), expected, "step {i}");
        assert_eq!(index.merges(), original.merges(), "step {i}");
        assert_eq!(index.collisions(), original.collisions(), "step {i}");
    }
    eprintln!(
        "index {} {} {}",
        index.store.len(),
        index.merges(),
        index.collisions()
    );
}
