// Stream generated inputs so memory is bounded by the largest case.
// Reuse the same Rust observations and K trace as the three-arm replay.
#[allow(dead_code)]
mod oracle {
    include!("read.rs");
    pub(super) fn observe(data: &[u8], op: u32, n: u32, sticky: bool) -> [u64; 15] {
        expected(data, op, n, sticky)
    }
}
mod k {
    include!(env!("PLAN_BINDINGS"));
}

fn main() {
    let mut state = 0x918d_7b29_02e3_4195u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as u32
    };
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-";
    let fragments: &[&[u8]] = &[
        b"",
        b"\0",
        b"\r\n",
        b"\x80",
        b"\xc0\xaf",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xf0\x9f\x8c\x8d",
        "élève".as_bytes(),
        "字".as_bytes(),
    ];
    let mut bytes = Vec::new();
    let mut text = Vec::new();
    let mut reads = [0u64; 9];
    let mut sticky_reads = [0u64; 9];
    let mut accepted = [0u64; 9];
    let mut entries = 0u64;
    for i in 0..1_000_000u32 {
        text.clear();
        let size = (next() % 129) as usize;
        text.extend((0..size).map(|_| alphabet[(next() % 64) as usize]));
        match i % 4 {
            0 => text.insert((next() as usize) % (size + 1), (i >> 2) as u8),
            1 => text.extend(fragments[next() as usize % fragments.len()]),
            2 => text.extend(next().to_le_bytes()),
            _ => {}
        }
        let expected = std::str::from_utf8(&text).is_ok_and(exact_plan::entry_identifier);
        assert_eq!(
            k::plan_entry_identifier(&text).unwrap(),
            expected,
            "entry case {i} {text:02x?}"
        );
        entries += 1;
        bytes.clear();
        let len = text.len() as u32;
        let n = [
            0,
            1,
            len,
            len + 1,
            len.saturating_sub(1),
            next(),
            u32::MAX,
            exact_plan::bytes::MAX_COUNT as u32,
            (1 << 24) - 1,
        ][next() as usize % 9];
        match i % 8 {
            0 => bytes.extend(next().to_le_bytes()),
            1 => bytes.extend((0..next() % 9).map(|_| next() as u8)),
            2 | 3 => bytes.extend(n.to_le_bytes()),
            _ => bytes.extend(len.to_le_bytes()),
        }
        bytes.extend(&text);
        if i % 8 == 1 {
            bytes.truncate((next() % 9) as usize);
        }
        if i % 8 == 6 {
            bytes.push(i as u8);
        }
        for op in 0..9 {
            for sticky in [false, true] {
                if sticky && !(1..=6).contains(&op) {
                    continue;
                }
                let mut trace = [u64::MAX; 15];
                let want = oracle::observe(&bytes, op, n, sticky);
                assert!(k::plan_probe_read(&bytes, op, n, sticky, &mut trace).unwrap());
                assert_eq!(
                    trace, want,
                    "case {i} op {op} n {n} sticky {sticky} {bytes:02x?}"
                );
                if sticky {
                    sticky_reads[op as usize] += 1;
                } else {
                    reads[op as usize] += 1;
                    accepted[op as usize] += u64::from(want[4] == 0);
                }
            }
        }
    }
    println!("entry: {entries} vectors");
    for i in 0..9 {
        println!("read_{i}: {} vectors, {} accepted", reads[i], accepted[i]);
        if sticky_reads[i] != 0 {
            println!("sticky_{i}: {} vectors", sticky_reads[i]);
        }
    }
}
