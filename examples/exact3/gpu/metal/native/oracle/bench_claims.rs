fn sample(swap: fn(&CAMetalLayer, Option<&Claim>, Option<&Claim>) -> bool, count: u32) -> u128 {
    let layer = CAMetalLayer;
    let first = Claim(Box::new(1));
    let second = Claim(Box::new(2));
    let swap = std::hint::black_box(swap);
    begin(std::ptr::null_mut());
    let start = std::time::Instant::now();
    for _ in 0..count {
        assert!(swap(&layer, None, Some(&first)));
        assert!(!swap(&layer, None, Some(&second)));
        assert!(!swap(&layer, Some(&second), None));
        assert_eq!(VALUE.get(), address(&first));
        assert!(swap(&layer, Some(&first), Some(&second)));
        assert_eq!(VALUE.get(), address(&second));
        assert!(swap(&layer, Some(&second), None));
        assert!(VALUE.get().is_null() && !LOCKED.get());
    }
    assert_eq!(READS.get(), count * 5);
    assert_eq!(WRITES.get(), count * 3);
    start.elapsed().as_nanos()
}

fn main() {
    let swap = match std::env::args().nth(1).as_deref() {
        Some("rust") => reference::swap,
        Some("k") => adapter::swap,
        _ => panic!("expected rust or k"),
    };
    sample(swap, 10_000);
    println!("{}", sample(swap, 250_000));
}
