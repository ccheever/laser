// Append this probe to private copies of the stock and adapted crates.
// Only the public mask API is called. A checked overflow is an answer.
fn main() {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let probe = |mask: &SparseStripMask, x, y| {
        let result = std::panic::catch_unwind(|| mask.coverage(x, y));
        match result {
            Ok(byte) => println!("mask {byte}"),
            Err(_) => println!("mask panic"),
        }
    };
    let span = |x, y, width, bytes| RowSpan { x, y, width, bytes };
    let mask = |spans| SparseStripMask {
        spans,
        ..Default::default()
    };
    for start in [0xfffffff0, 0xfffffff5] {
        let m = mask(vec![span(start, 0, 32, vec![])]);
        probe(&m, 5, 0);
        probe(&m, 0xfffffff5, 0);
        probe(&m, 5, 1);
    }
    let unsorted = mask(vec![
        span(10, 5, 4, vec![]),
        span(0, 1, 4, vec![1, 2, 3, 4]),
        span(2, 3, 2, vec![9, 8]),
        span(0, 0, 8, vec![]),
        span(5, 9, 2, vec![7, 7]),
        span(1, 2, 3, vec![4, 5, 6]),
    ]);
    probe(&unsorted, 5, 9);
    let mut state = 0xa43e8d0b_u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state >> 8
    };
    for i in 0..2048 {
        let mut spans = Vec::new();
        for _ in 0..i % 65 {
            let start = if next() % 16 == 0 {
                u32::MAX - next() % 8
            } else {
                next() % 32
            };
            let width = next() % 9;
            let bytes = if next() % 2 == 0 {
                vec![]
            } else {
                vec![next() as u8; width as usize]
            };
            spans.push(span(start, next() % 8, width, bytes));
        }
        if i % 2 == 0 {
            spans.sort_by_key(|s| (s.y, s.x.wrapping_add(s.width)));
        }
        let m = mask(spans);
        for x in [next() % 32, 0, u32::MAX, u32::MAX - next() % 8] {
            probe(&m, x, next() % 8);
        }
    }
    std::panic::set_hook(old);
    #[cfg(adapted_probe)]
    {
        gp_k::FLIP_MASK.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(
            unsorted.coverage(5, 9),
            7 ^ 1,
            "discarded gp_lookup_byte result"
        );
        println!("mask perturbation observed");
    }
}
