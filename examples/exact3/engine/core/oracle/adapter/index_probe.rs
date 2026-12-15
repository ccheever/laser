// Compare the debug work counter after each public operation. Rust's
// private value_mut charges the same hash and probes as one lookup.
extern crate alloc;
use exact_core::{codec::KeyedIndex as Original, CoreFault};
#[allow(dead_code)]
#[path = "workspace/engine/core/src/codec.rs"]
mod codec;

fn main() {
    let mut a = Original::new(47);
    let mut b = codec::KeyedIndex::new(47);
    let keys: Vec<Vec<u8>> = [0, 1, 7, 8, 9, 15, 16, 17, 255, 256, 257, 4097]
        .into_iter()
        .map(|n| (0..n).map(|i| i as u8).collect())
        .collect();
    for (i, key) in keys.iter().enumerate() {
        for value in [usize::MAX - i, i] {
            assert_eq!(a.insert(key, value), b.insert(key, value));
            assert_eq!(a.operations(), b.operations());
        }
    }
    let mut held = a.clone();
    let mut saved = b.clone();
    for (i, key) in keys.iter().enumerate() {
        let old = a.lookup(key);
        let edit = b.value_mut(key).unwrap();
        assert_eq!(old, Some(*edit));
        assert_eq!(held.erase(key), saved.erase(key));
        assert_eq!(held.operations(), saved.operations());
        *edit = i;
        assert_eq!(a.operations(), b.operations());
        assert_eq!(b.lookup(key), Some(i));
        assert_eq!(a.lookup(key), old);
        assert_eq!(a.operations(), b.operations());
        assert_eq!(b.erase(key), Some(i));
        assert_eq!(a.erase(key), old);
        assert_eq!(a.operations(), b.operations());
        assert_eq!(a.lookup(key), b.value_mut(key).copied());
        assert_eq!(a.operations(), b.operations());
    }
    assert!(b.operations() > 0);
    println!(
        "index keys {} operations {} snapshot {}",
        keys.len(),
        b.operations(),
        saved.operations()
    );
}
