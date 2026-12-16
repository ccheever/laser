    pub fn measure() {
        use std::hint::black_box;
        let p = pacer(0);
        let shared = &p.shared;
        let count = black_box(250_000u64);
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..count {
            let generation = shared.begin_update();
            let paused = shared.deliver(None, DisplayUpdate { serial: 0 }, generation);
            assert!(!paused);
            let update = p.next(Duration::ZERO).unwrap().unwrap();
            sum += black_box(update.update.serial);
        }
        let ns = start.elapsed().as_nanos();
        assert_eq!(sum, count * (count + 1) / 2);
        assert_eq!(shared.slot().begun, count);
        println!("{count} {sum} {ns}");
    }
