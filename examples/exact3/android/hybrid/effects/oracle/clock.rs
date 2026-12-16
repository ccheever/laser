// Fixed instants expose the real Duration arithmetic without a wall-clock wait.
#[test]
fn ah_clock_readings() {
    use std::time::Duration;
    let clock = PauseableClock::new();
    let mut random = 0x7acc_f11du64;
    for i in 0..96 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        let ns = [
            0,
            1,
            999_999,
            1_000_000_001,
            999_999_999,
            1_000_000_000,
            9_007_199_254_740_993,
            random >> 8,
        ][i % 8];
        let paid = [0., 0.000001, 42., 1000., 8e12][i % 5];
        clock
            .paused_at
            .set(Some(clock.origin + Duration::from_nanos(ns)));
        clock.paused_ms.set(paid);
        crate::ah_trace::emit(
            32,
            &crate::ah_trace::words(&[ns, paid.to_bits()]),
            &clock.now_ms().to_bits().to_le_bytes(),
        );
    }
}
