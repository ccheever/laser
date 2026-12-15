use exact_plan::bytes::{Reader, Sticky, MAX_COUNT};
use exact_plan::PlanError;
use std::io::{BufWriter, Write};

fn error(e: &PlanError) -> [u64; 3] {
    match e {
        PlanError::Truncated { needed, available } => [1, *needed as u64, *available as u64],
        PlanError::BadCount(n) => [10, *n as u64, 0],
        PlanError::BadUtf8 => [11, 0, 0],
        _ => panic!("{e:?}"),
    }
}

fn expected(bytes: &[u8], op: u32, n: u32, sticky: bool) -> [u64; 15] {
    let mut r = Reader::new(bytes);
    let mut t = [0; 15];
    t[0] = r.peek().map_or(u32::MAX, u32::from) as u64;
    t[1] = r.reserve(n as usize, op as usize) as u64;
    let first = match op {
        0 => r.bytes(n as usize).map(|s| {
            t[3] = s.len() as u64;
            0
        }),
        1 => r.u8().map(u64::from),
        2 => r.u16().map(u64::from),
        3 => r.count().map(|x| x as u64),
        4 => r.u32().map(u64::from),
        5 => r.i32().map(|x| x as u32 as u64),
        6 => r.f64().map(f64::to_bits),
        7 => r.str().map(|s| {
            t[3] = s.len() as u64;
            4
        }),
        8 => r.u64(),
        _ => unreachable!(),
    };
    match &first {
        Ok(v) => t[2] = *v,
        Err(e) => {
            if op == 7 {
                t[2] = r.position() as u64;
            }
            t[4..7].copy_from_slice(&error(e));
        }
    }
    t[7] = r.position() as u64;
    t[8] = r.remaining() as u64;
    if sticky {
        let mut s = Sticky::new(Reader::new(bytes));
        let word = match op {
            1 => s.u8() as u64,
            2 => s.u16() as u64,
            3 => s.count() as u64,
            4 => s.u32() as u64,
            5 => s.i32() as u32 as u64,
            6 => s.f64().to_bits(),
            _ => unreachable!(),
        };
        assert_eq!(
            (word, s.position() as u64, s.failed()),
            (t[2], t[7], first.is_err())
        );
        assert_eq!(s.reserve(100, 4), r.reserve(100, 4));
        t[9] = s.u8() as u64;
        t[13] = s.position() as u64;
        if let Err(e) = s.finish() {
            t[10..13].copy_from_slice(&error(&e));
        }
    } else {
        match r.u8() {
            Ok(b) => t[9] = b as u64,
            Err(e) => t[10..13].copy_from_slice(&error(&e)),
        }
        t[13] = r.position() as u64;
    }
    t[14] = bytes
        .get(t[13] as usize)
        .copied()
        .map_or(u32::MAX, u32::from) as u64;
    t
}

fn main() {
    let mut file = BufWriter::new(std::fs::File::create("read.bin").unwrap());
    let mut count = 0;
    let mut check = |data: &[u8], op: u32, n: u32, sticky: bool| {
        let want = expected(data, op, n, sticky);
        // Store long zero-filled tails sparsely for the Wasm replay.
        let prefix = if data.len() > MAX_COUNT {
            assert!(data[4..].iter().all(|b| *b == 0));
            &data[..4]
        } else {
            data
        };
        for x in [data.len() as u32, prefix.len() as u32, op, n, sticky as u32] {
            file.write_all(&x.to_le_bytes()).unwrap();
        }
        file.write_all(prefix).unwrap();
        for x in want {
            file.write_all(&x.to_le_bytes()).unwrap();
        }
        count += 1;
    };
    // plan/tests/format.rs::a_count_is_bounded_by_max_count_and_the_bytes_left
    let mut large = vec![0; MAX_COUNT + 5];
    for n in [(1 << 24) + 1908, MAX_COUNT, MAX_COUNT + 1] {
        large[..4].copy_from_slice(&(n as u32).to_le_bytes());
        check(&large, 3, 0, false);
    }
    drop(large);
    for w in [
        0u64,
        1,
        0x8000000000000000,
        0x7ff0000000000001,
        0xfff8123422334455,
        u64::MAX,
    ] {
        for len in 0..=8 {
            for op in 0..9 {
                check(&w.to_le_bytes()[..len], op, u32::MAX, false);
                if (1..=6).contains(&op) {
                    check(&w.to_le_bytes()[..len], op, 1, true);
                }
            }
        }
    }
    // Same alignment and tail matrix as format.rs, at Reader::str's boundary.
    let broken: &[&[u8]] = &[
        &[0x80],
        &[0xc0, 0xaf],
        &[0xe0, 0x9f, 0xbf],
        &[0xed, 0xa0, 0x80],
        &[0xf0, 0x8f, 0xbf, 0xbf],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xf5, 0x80, 0x80, 0x80],
        &[0xf0, 0x9f, 0x92],
    ];
    for pad in 0..192 {
        let mut w = exact_plan::bytes::Writer::default();
        w.string(&format!(
            "{}é日📬\u{10ffff}{}",
            "x".repeat(pad),
            "🦉".repeat(40)
        ));
        check(&w.into_vec(), 7, 0, false);
        for bad in broken {
            for tail in [0, 128] {
                let mut w = exact_plan::bytes::Writer::default();
                w.string(&"x".repeat(pad + bad.len() + tail));
                w.u8(128);
                let mut input = w.into_vec();
                input[4 + pad..4 + pad + bad.len()].copy_from_slice(bad);
                check(&input, 7, 0, false);
            }
        }
    }
    let mut seed = 0x723ab19du32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    for _ in 0..10000 {
        let len = (next() % 80) as usize;
        let mut data: Vec<_> = (0..len).map(|_| next() as u8).collect();
        let op = next() % 9;
        let n = next() % 100;
        let sticky = (1..=6).contains(&op) && next() & 1 == 1;
        if op == 7 && len >= 4 {
            data[..4].copy_from_slice(&(len as u32 - 4).to_le_bytes());
        }
        check(&data, op, n, sticky);
    }
    println!("reader: {count} vectors");
}
