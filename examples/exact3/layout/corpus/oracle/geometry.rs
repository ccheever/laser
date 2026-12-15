// The binary has no library target. Compile the original module and run its
// embedded tests again with forwarding receivers in scope to record calls.
mod stock {
    include!(env!("LC_GEOMETRY"));

    pub fn observe(want: &Frames, got: &Frames) -> (Comparison, u64) {
        let mut calls = 0;
        let answer = compare_with(want, got, || calls += 1);
        (answer, calls)
    }
}

mod harvest {
    use super::stock::{self, Comparison, Difference, Frame, Frames};
    use std::io::Write;

    fn tape(frames: &Frames) -> Vec<i32> {
        let mut words = vec![0; 1 + frames.len() * 17];
        words[0] = frames.len() as i32;
        for (node, row) in frames.iter().enumerate() {
            let Some(frame) = row else { continue };
            let p = node * 17 + 1;
            words[p] = 1;
            words[p + 1..p + 5].copy_from_slice(&frame.rect);
            words[p + 5..p + 7].copy_from_slice(&frame.scroll);
            if let Some(port) = frame.port {
                words[p] |= 2;
                words[p + 7..p + 11].copy_from_slice(&port);
            }
            for (i, list) in [&frame.text, &frame.pieces, &frame.fragments].iter().enumerate() {
                if let Some(rects) = list {
                    words[p] |= 4 << i;
                    words[p + 11 + i * 2] = words.len() as i32;
                    words[p + 12 + i * 2] = rects.len() as i32;
                    for rect in rects.iter() {
                        words.extend(rect);
                    }
                }
            }
        }
        words
    }

    fn record(want: &Frames, got: &Frames) -> Comparison {
        let (result, work) = stock::observe(want, got);
        let missing = stock::unpublished_in(want, got);
        let mut file = std::fs::OpenOptions::new()
            .create(true).append(true).open(std::env::var("LC_VECTORS").unwrap()).unwrap();
        let formatted = result.difference.map(|d| d.to_string()).unwrap_or_default();
        writeln!(file, "{:?}\t{:?}\t{:?}\t{}\t{}\t{}",
                 tape(want), tape(got), missing, result.unpublished, work, formatted).unwrap();
        result
    }

    fn compare(want: &Frames, got: &Frames) -> Option<Difference> {
        record(want, got).difference
    }

    fn compare_all(want: &Frames, got: &Frames) -> Comparison {
        record(want, got)
    }

    fn compare_with(want: &Frames, got: &Frames, mut tick: impl FnMut()) -> Comparison {
        let (_, work) = stock::observe(want, got);
        for _ in 0..work { tick(); }
        record(want, got)
    }

    fn unpublished_in(want: &Frames, got: &Frames) -> Vec<usize> {
        record(want, got);
        stock::unpublished_in(want, got)
    }

    include!(env!("LC_FIXTURES"));

    #[test]
    fn boundaries() {
        record(&vec![], &vec![]);
        let some = Some(Frame::default());
        let mut span = Frame::default();
        span.pieces = Some(vec![[0; 4]]);
        let mut empty = Frame::default();
        empty.pieces = Some(vec![]);
        let choices = [None, some, Some(span), Some(empty)];
        for x in &choices {
            for y in &choices {
                record(&vec![x.clone()], &vec![y.clone()]);
            }
        }
        let mut seed = 1186u32;
        let mut pick = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            choices[(seed >> 30) as usize].clone()
        };
        for _ in 0..16 {
            let a = (0..6).map(|_| pick()).collect();
            let b = (0..6).map(|_| pick()).collect();
            record(&a, &b);
        }
    }
}
