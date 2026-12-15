use exact_layout::*;
fn draw(seed: &mut u64) -> u32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as u32
}
pub fn measure(n: usize) {
    let start = std::time::Instant::now();
    let mut seed = 491;
    let mut digest = 0u64;
    let arena = FragmentArena::default();
    for _ in 0..n {
        let bytes = (0..draw(&mut seed) % 12)
            .map(|_| draw(&mut seed) as u8)
            .collect();
        let id = arena.intern_break(bytes);
        digest = digest.rotate_left(7) ^ u64::from(id.0);
    }
    let mid = start.elapsed();
    let mut ex = ExclusionSpaceInterner::default();
    let mut live = Vec::new();
    for _ in 0..n {
        let rects = (0..draw(&mut seed) % 4)
            .map(|_| ExclusionRect {
                rect: LayoutRect {
                    x: LayoutUnit::from_raw(draw(&mut seed) as i32),
                    ..Default::default()
                },
                side: FloatSide::Left,
            })
            .collect();
        if let Some(id) = ex.intern(ExclusionSpace { rects }) {
            digest = digest.rotate_left(7) ^ u64::from(id.0);
            live.push(id);
            if draw(&mut seed) & 1 == 0 {
                let i = draw(&mut seed) as usize % live.len();
                let old = live.swap_remove(i);
                digest = digest.rotate_left(7) ^ u64::from(ex.release(old));
            }
        }
    }
    let elapsed = start.elapsed();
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
