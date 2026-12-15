// Use the exact private source, including the stock data sort and dirty threshold.
use mirror::{Dirty, Mirror};

fn snapshot(m: &Mirror) -> Vec<(u32, u32)> {
    let mut live = m.clone();
    let mut ranges = vec![];
    live.drain(|a, bytes| {
        assert_eq!(bytes, m.bytes(a, a + bytes.len() as u32 / 4));
        ranges.push((a, a + bytes.len() as u32 / 4));
    });
    ranges
}

fn traces() {
    let fill = [11, 22, 33, 44];
    let mut m = Mirror::new(&fill);
    let mut arrived = Dirty::default();
    for (lo, hi) in [(7, 9), (1, 3), (8, 10), (4, 4), (3, 5)] {
        arrived.mark(lo, hi);
    }
    let mut steps = vec![
        (0, 2, 0),
        (1, 5, 1),
        (2, 0, 2),
        (3, 9, 2),
        (3, 1, 4),
        (4, 6, 0),
        (5, 0, 0),
        (6, 0, 0),
        (7, 0, 0),
        (5, 0, 0),
        (1, 0, 1),
        (1, 5, 1),
        (1, 2, 1),
        (1, 1, 1),
        (5, 0, 0),
        (2, 7, 0),
        (2, 4, 0),
        (4, 0, 0),
        (8, 0, 0),
        (9, 0, 0),
        (3, 1, 2),
        (6, 0, 0),
        (4, 2, 0),
        (1, 6, 1),
        (7, 0, 0),
    ];
    let mut seed = 401u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for _ in 0..65 {
        let op = next() % 9;
        steps.push((op, next() % 12, if op == 1 { 1 } else { next() % 5 }));
    }
    for (op, a, n) in steps {
        let raw = next();
        let data = raw.to_le_bytes().repeat(n as usize);
        let mut charge = 0;
        match op {
            0 => m.reserve(a),
            1 => charge = m.set(a, &raw.to_le_bytes()),
            2 => charge = m.set_slice(a, &data),
            3 => {
                charge = m.write_run(a, n, |dst| {
                    for b in dst {
                        *b ^= raw as u8;
                    }
                })
            }
            4 => m.truncate(a),
            5 => m.drain(|_, _| {}),
            6 => m.mark_all(),
            7 => m.replay(Some(&arrived)),
            8 => m.replay(None),
            9 => m = Mirror::of(4, vec![17; 16]),
            _ => unreachable!(),
        }
        let runs = snapshot(&m);
        assert!(runs.len() <= 8);
        let mut row = vec![
            op,
            a,
            n,
            raw,
            charge as u32,
            m.len(),
            m.byte_len() as u32,
            runs.len() as u32,
        ];
        row.extend((0..17).map(|i| u32::from_le_bytes(m.get(i).try_into().unwrap())));
        for (lo, hi) in runs {
            row.extend([lo, hi]);
        }
        row.resize(41, 0);
        words("mirror", &row);
    }
}

fn dirty_trace() {
    let mut d = Dirty::default();
    // Seed non-monotonic intervals, both nested and touching.
    for (lo, hi) in [
        (8, 10),
        (9, 13),
        (3, 4),
        (7, 8),
        (4, 5),
        (30, 30),
        (12, 14),
        (3, 5),
        (1, 2),
        (0, 8),
        (20, 21),
        (21, 23),
        (19, 20),
    ] {
        d.mark(lo, hi);
        let mut row = vec![lo, hi, d.raw().len() as u32];
        for &(a, b) in d.raw() {
            row.extend([a, b]);
        }
        row.resize(25, 0);
        words("dirty", &row);
    }
    let mut d = Dirty::default();
    for i in 0..4096 {
        d.mark((i % 2) * 2, (i % 2) * 2 + 1);
    }
    let mut row = vec![d.raw().len() as u32];
    for &(a, b) in d.raw() {
        row.extend([a, b]);
    }
    words("threshold", &row);
    for x in [
        0,
        1,
        63,
        64,
        65,
        127,
        128,
        129,
        4095,
        4096,
        4097,
        1 << 30,
        (1 << 30) + 1,
        1 << 31,
    ] {
        words("capacity", &[x, mirror::capacity(x)]);
    }
}
