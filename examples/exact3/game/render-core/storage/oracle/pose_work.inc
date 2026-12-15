pub fn size() -> (usize, usize) {
    (size_of::<Runs>(), size_of::<Poses>())
}
pub fn measure(workload: u32) -> u64 {
    use std::hint::black_box;
    let mut digest = 0u64;
    let mut feed = |x: u64| {
        digest = digest.wrapping_mul(1099511628211) ^ x;
    };
    if workload == 2 {
        let mut p = Instances::default();
        let keys: Vec<_> = (0..512u32)
            .map(|i| {
                let owner = Owner::Instance {
                    scope: (i % 3, i % 5),
                    key: std::rc::Rc::from(i.to_le_bytes().as_slice()),
                };
                ((i % 2 == 0).then_some(ViewId(i / 7)), owner)
            })
            .collect();
        for round in 0..6 {
            for k in &keys {
                feed(u64::from(p.acquire(k)));
                feed(u64::from(p.acquire(k)));
            }
            feed(p.taken().len() as u64);
            for i in 0..512 {
                let k = &keys[(i * 73 + round) % 512];
                p.release(k);
                feed(u64::from(p.slot(k).unwrap()));
                p.release(k);
                feed(u64::from(p.slot(k).unwrap_or(u32::MAX)));
            }
        }
    } else if workload == 0 {
        let mut pool = Runs::above(0);
        let mut active = Vec::new();
        for i in 0..512u32 {
            let n = i % 4 + 1;
            active.push((pool.take(n), n));
            feed(u64::from(pool.take(1)));
        }
        for round in 0..8 {
            for &(first, n) in &active {
                pool.give(first, n);
            }
            active.clear();
            for i in 0..512u32 {
                let n = black_box((i + round) % 4 + 1);
                let at = pool.take(n);
                feed(u64::from(at));
                active.push((at, n));
            }
            feed(u64::from(pool.high));
        }
    } else {
        let mut p = Poses::default();
        for frame in 0..128u32 {
            p.turn();
            let mut value = Pose::IDENTITY;
            value.translation.x = black_box(frame) as f32 + 0.5;
            let handle = p.instances.take_run(2, 42, 77);
            feed(p.write(handle.first, &value, false));
            let encoded = encode(&value);
            for start in [frame % 127, 4070 + frame % 101] {
                feed(p.write_entity_run(start, 32, frame % 7 == 0, |dst| {
                    for row in dst.chunks_exact_mut(40) {
                        row.copy_from_slice(&encoded);
                    }
                }));
                let (lo, hi) = p.pair(start + 4);
                feed(lo.translation.x.to_bits() as u64);
                feed(hi.translation.x.to_bits() as u64);
            }
            feed(p.finish(false, false));
            for generation in 0..2 {
                for mirror in p.mirrors(generation) {
                    mirror.drain(|at, span| {
                        let bytes = black_box(span);
                        feed(u64::from(at));
                        feed(bytes.len() as u64);
                        feed(u64::from(u32::from_le_bytes(
                            bytes[..4].try_into().unwrap(),
                        )));
                    });
                }
            }
            p.instances.give_run(handle);
        }
        let (a, b) = p.lens();
        feed(u64::from(a));
        feed(u64::from(b));
    }
    digest
}
