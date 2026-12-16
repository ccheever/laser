include!("reference.rs");

fn compare(rows: &[Defect]) {
    let mut x = 0x5eed_u64;
    let mut next = |n: usize| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((x >> 32) as usize) % n
    };
    let parts = [
        "", " ", "\r\n", "\t", "\u{85}", "\u{2028}", "☃", "\u{3000}", "\u{200b}", "x\ry", "\n",
        "! ", "x", "0", "\0", "é",
    ];
    let mut count = 0;
    for i in 0..iterations() {
        let mut d = Defect {
            id: String::new(),
            class: String::new(),
            platform: String::new(),
            unit: String::new(),
            seed: String::new(),
            expect: String::new(),
            awaited: None,
        };
        for s in [&mut d.unit, &mut d.seed, &mut d.expect] {
            for _ in 0..next(5) {
                s.push_str(parts[next(parts.len())]);
            }
        }
        if next(2) == 0 {
            d.awaited = Some(parts[next(parts.len())].into());
        }
        assert_eq!(
            rust(&d),
            k(&d),
            "case {i}: {:?}",
            (&d.unit, &d.seed, &d.expect, &d.awaited)
        );
        let prefix = if next(3) == 0 {
            rows[next(rows.len())].witness_prefix()
        } else {
            d.witness_prefix()
        };
        let mut data = vec![];
        for _ in 0..next(6) {
            if next(3) != 0 {
                data.extend_from_slice(prefix.as_bytes());
            }
            if next(3) == 0 {
                data.extend_from_slice(d.expect.as_bytes());
            }
            if next(2) == 0 {
                data.push((i % 256) as u8);
            }
            data.extend_from_slice(parts[next(parts.len())].as_bytes());
            if next(2) == 0 {
                data.push(13);
            }
            if next(3) != 0 {
                data.push(10);
            }
        }
        let line = witness(&data, &prefix, &d.expect);
        let p = ffi::lo_defects_witness(&data, prefix.as_bytes(), d.expect.as_bytes()).unwrap();
        let other = (p != u64::MAX).then(|| {
            let start = (p >> 32) as usize;
            std::str::from_utf8(&data[start..start + p as u32 as usize]).unwrap()
        });
        assert_eq!(
            line.as_deref(),
            other,
            "case {i}: {:?}",
            (&data, &prefix, &d.expect)
        );
        count += 1;
    }
    println!("{count}");
}
