fn records(seed: &mut u32) {
    for flags in [0, 1, 8, 32768, 32777] {
        for b in 0..3 {
            for w in [
                0u32, 0x3f888888, 0x80808080, 0xff00003f, 0x7fffffff, 0x80000000,
            ] {
                for m in 0..2 {
                    let order = if m == 0 {
                        Order::Y
                    } else {
                        Order::Key(w as i32)
                    };
                    let key = std::panic::catch_unwind(|| {
                        order_probe(blend(b), -7, order, f32::from_bits(w), flags)
                    })
                    .unwrap_or(u64::MAX);
                    row(
                        "syncorder",
                        &[flags, b, m, w, key as u32, (key >> 32) as u32],
                    );
                }
            }
        }
    }
    for case in 0..9 {
        let bytes = std::array::from_fn(|_| random(seed) as u8);
        let mut prior = bytes;
        if case == 5 {
            prior[47] ^= 1;
        }
        let old = Old {
            sort: if case == 2 { 0 } else { 1 },
            words: [(case == 3) as u32, (case == 4) as u32],
            payload: (case != 6).then_some(0),
        };
        let mut w = vec![case, old.sort as u32, old.words[0], old.words[1]];
        let ok = reuse_probe(
            case == 1,
            (case != 7).then_some(old),
            1,
            [0, 0],
            &[prior],
            bytes,
        );
        w.push(ok as u32);
        w.extend(halves(hash_probe(&bytes)));
        for a in [bytes, prior] {
            w.extend(
                a.chunks_exact(4)
                    .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
            )
        }
        row("reuse", &w);
    }
    for i in 0..56 {
        let size = [0., -1., f32::NAN, 1., 10., 0.34, 37., f32::INFINITY][i % 8];
        let a = if i % 3 == 0 { 7.5f32 } else { 6. };
        let mut w = vec![
            size.to_bits(),
            a.to_bits(),
            (i % 14) as u32,
            i as u32,
            56,
            (i & 1) as u32,
            ((i >> 1) & 1) as u32,
        ];
        if pos(size) {
            w.extend(digit_probe(
                Number::new(1, size, [255; 4]),
                (i % 14) as u8,
                i,
                56,
                i & 1 != 0,
                i & 2 != 0,
                a,
            ));
        }
        row("digit", &w);
    }
}
