use exact_layout::*;
fn draw(seed: &mut u64) -> u32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as u32
}

fn compare(trace: &mut Vec<u8>, index: usize, result: u64, seed: u64) {
    if cfg!(lists_adapter) {
        let actual = result.to_le_bytes();
        if actual != trace[index * 8..index * 8 + 8] {
            let mut copy = seed;
            let token: Vec<u8> = (0..draw(&mut copy) % 12)
                .map(|_| draw(&mut copy) as u8)
                .collect();
            let mut copy = seed;
            let xs: Vec<i32> = (0..draw(&mut copy) % 4)
                .map(|_| draw(&mut copy) as i32)
                .collect();
            panic!(
                "churn divergence at {index}, seed {seed}, token {token:?} or exclusion x {xs:?}, got {actual:?}, expected {:?}",
                &trace[index * 8..index * 8 + 8]
            );
        }
    } else {
        trace.extend(result.to_le_bytes());
    }
}

pub fn measure(n: usize) {
    let path = format!("churn-{n}.bin");
    let mut trace = if cfg!(lists_adapter) {
        std::fs::read(&path).unwrap()
    } else {
        Vec::with_capacity(n * 16)
    };
    let start = std::time::Instant::now();
    let mut seed = 491;
    let mut digest = 0u64;
    let arena = FragmentArena::default();
    for index in 0..n {
        let input = seed;
        let bytes = (0..draw(&mut seed) % 12)
            .map(|_| draw(&mut seed) as u8)
            .collect();
        let id = arena.intern_break(bytes);
        compare(&mut trace, index, u64::from(id.0), input);
        digest = digest.rotate_left(7) ^ u64::from(id.0);
    }
    let mid = start.elapsed();
    let mut ex = ExclusionSpaceInterner::default();
    let mut live = Vec::new();
    for index in 0..n {
        let input = seed;
        let rects = (0..draw(&mut seed) % 4)
            .map(|_| ExclusionRect {
                rect: LayoutRect {
                    x: LayoutUnit::from_raw(draw(&mut seed) as i32),
                    ..Default::default()
                },
                side: FloatSide::Left,
            })
            .collect();
        let mut result = u64::MAX;
        if let Some(id) = ex.intern(ExclusionSpace { rects }) {
            digest = digest.rotate_left(7) ^ u64::from(id.0);
            result = u64::from(id.0);
            live.push(id);
            if draw(&mut seed) & 1 == 0 {
                let i = draw(&mut seed) as usize % live.len();
                let old = live.swap_remove(i);
                let released = u64::from(ex.release(old));
                digest = digest.rotate_left(7) ^ released;
                result |= (1 + released) << 32;
            }
        }
        compare(&mut trace, n + index, result, input);
    }
    let elapsed = start.elapsed();
    assert_eq!(trace.len(), n * 16);
    if !cfg!(lists_adapter) {
        std::fs::write(path, trace).unwrap();
    }
    for &id in live.iter().step_by(17) {
        digest = digest.rotate_left(7) ^ ex.get(id).unwrap().rects.len() as u64;
    }
    println!(
        "{n} {} {digest:016x} {} {}",
        live.len(),
        mid.as_micros(),
        elapsed.as_micros()
    );
}
