mod fence_cases {
    use super::{draw, k};
    // The pinned methods are inserted unchanged, with the same queue and
    // fence types they observe. Exercise sequence wrap, stale entries,
    // absent queue positions and both None and Some(0) visits.
    enum Verdict {
        Idle,
    }
    struct Queue {
        queue: Vec<()>,
        back_fences: (u64, Vec<(u64, Option<u64>)>, Verdict),
    }
    impl Queue {
        // STOCK FENCES
    }
    pub(super) fn fences() -> usize {
        let mut seed = 1209;
        let mut cases = 0;
        for start in [0, u64::MAX - 4, u64::MAX, 1 << 32] {
            let mut queue = Queue {
                queue: vec![],
                back_fences: (start, vec![], Verdict::Idle),
            };
            let mut words = vec![];
            let mut sequence = start;
            for _ in 0..250_000 {
                let push = draw(&mut seed) % 3 == 0;
                let queued = draw(&mut seed) % 17;
                queue.queue.resize(queued as usize, ());
                let want = match draw(&mut seed) % 3 {
                    0 => None,
                    1 => Some(0),
                    _ => Some(seed),
                };
                let answer = if push {
                    queue.push_queue_fence(want);
                    words.extend([0; 3]);
                    None
                } else {
                    queue.advance_back_fence_on_pop()
                };
                let mut out = [0; 5];
                let mut scratch = vec![0; words.len() / 3];
                assert!(k::ce_routes_fences(
                    push,
                    sequence,
                    queued,
                    want.is_some(),
                    want.unwrap_or_default(),
                    &mut words,
                    &mut scratch,
                    &mut out
                )
                .unwrap());
                words.truncate(out[1] as usize * 3);
                sequence = out[0];
                assert_eq!(sequence, queue.back_fences.0);
                assert_eq!(
                    answer,
                    (out[2] != 0).then_some((out[3] != 0).then_some(out[4]))
                );
                assert_eq!(words.len(), 3 * queue.back_fences.1.len());
                for (p, (seq, value)) in words.chunks_exact(3).zip(&queue.back_fences.1) {
                    assert_eq!((p[0], (p[1] != 0).then_some(p[2])), (*seq, *value));
                }
                cases += 1;
            }
        }
        cases
    }
}
