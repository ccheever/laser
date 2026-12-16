use super::*;
pub fn run() {
    let seed = 0x636c69656e742101u64;
    let mut x = seed;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    app::boundaries();
    let mut hit = [0; 10];
    for i in 0..1_000_000 {
        let seq = next();
        let date = next();
        hit[8] += state::load_generated(seq);
        let mut h = [0; 32];
        for v in h.chunks_exact_mut(8) {
            v.copy_from_slice(&next().to_le_bytes());
        }
        let mut k = h;
        k[(next() % 32) as usize] ^= 1;
        let a = signature_hex(&h);
        let b = signature_hex(&k);
        hit[9] += app::random(i as u64, &a, seq) as usize;
        let old = if i % 25 == 0 {
            0
        } else if i % 3 == 0 {
            next()
        } else {
            seq
        };
        hit[0] += receipt(
            old,
            if i % 19 == 0 { &a[..63] } else { &a },
            (i % 5 != 0).then_some(date),
            seq,
            if i % 6 == 0 { next() } else { date },
            if i % 2 == 1 { &a } else { &b },
            false,
        ) as usize;
        hit[1] += age(
            seq,
            date,
            next() % 2 == 0,
            &a,
            if i % 2 == 0 { &a } else { &b },
            false,
        ) as usize;
        text(
            i % 3,
            &a,
            &b,
            next(),
            if i % 2 == 0 { 0 } else { next() },
            next() % 2 == 1,
            false,
        );
        hit[2] += 1;
        hit[3] += head(seq, h, k, (next() % 13) as u32, next() as usize, false) as usize;
        let id = [
            seq,
            date,
            if i % 3 == 0 { next() } else { seq },
            if i % 4 == 0 { next() } else { date },
        ];
        let (valid, decoded) = state::random(seq, h, i);
        hit[5] += valid;
        hit[6] += decoded;
        let mask = if i % 7 == 0 {
            0
        } else if i % 2 == 0 {
            1 << (seq % 17)
        } else {
            seq as u32
        };
        hit[7] += exchange::trial(i % 4, mask, false) as usize;
        hit[4] += cache::trial(
            (next() % 32) as u32,
            std::array::from_fn(|_| (next() % 8) as u32),
            id,
            false,
        ) as usize;
    }
    for (kind, ok) in [
        "receipt", "age", "text", "head", "cache", "encode", "decode", "exchange", "load", "app",
    ]
    .into_iter()
    .zip(hit)
    {
        assert!(ok > 0 && (kind == "text" || ok < 1_000_000));
        println!(
            "{}",
            json!({"kind":kind,"seed":seed,"ok":ok,"refused":1_000_000-ok})
        );
    }
}
