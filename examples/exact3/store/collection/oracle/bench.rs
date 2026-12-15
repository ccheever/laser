use std::{hint::black_box, time::Instant};
#[path = "../../../../native/col.rs"]
mod k;
fn main() {
    let mut expected = None;
    for pair in 0..10 {
        for arm in [pair % 2, 1 - pair % 2] {
            let start = Instant::now();
            let mut digest = 0u64;
            for i in 0..1_000_000u32 {
                let id = black_box(i.wrapping_mul(0x9e3779b9));
                let bytes = if arm == 0 {
                    exact_collection::storage::collection_prefix(id)
                } else {
                    let mut bytes = [0; 6];
                    assert_eq!(k::col_collection_prefix(id, &mut bytes).unwrap(), 6);
                    bytes
                };
                for b in black_box(bytes) {
                    digest = digest.rotate_left(5) ^ u64::from(b);
                }
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(*expected.get_or_insert(digest), digest);
            println!("prefix {pair} {} {ns} {digest}", ["Rust", "K"][arm]);
        }
    }
}
