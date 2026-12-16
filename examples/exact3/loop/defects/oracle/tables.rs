fn tables() {
    let mut ev = vec![0; 4096];
    let mut text = vec![0; 4096];
    let mut rows = vec![0; 4096];
    let mut dst = vec![0; 4096];
    let mut fields = vec![0; 512];
    let mut seed = 0x5eed_u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) as usize) % n
    };
    let values = [
        "''",
        "'test'",
        "'雪'",
        "'😀'",
        "\"\\n\"",
        "\"\\u0000\"",
        "'''a\nb'''",
        "\"a\\tb\"",
        "'x\\y'",
    ];
    let mut count = 0;
    for i in 0..iterations() {
        let mut s = String::new();
        if i % 29 == 0 {
            s.push_str("# comment\r\n");
        }
        for j in 0..=pick(3) {
            let mut value = || values[pick(values.len())];
            s.push_str(&format!(
                "[[defect]]\nid='d{i}-{j}'\nclass={}\nplatform={}\nunit={}\nseed={}\nexpect={}\n",
                value(),
                value(),
                value(),
                value(),
                value()
            ));
            if pick(2) == 0 {
                s.push_str(&format!("awaited={}\n", values[pick(values.len())]));
            }
        }
        match i % 16 {
            0 => s.push_str("extra=1\n"),
            1 => s.push_str("[[defect]]\n"),
            2 => s.push_str("bad"),
            3 => s.push_str("id=2"),
            4 => s.push_str("a='\u{1}'"),
            5 => s.push_str("[[defect]]\nid=42"),
            6 => s.push_str("[[defect]]\nid=[['x']]"),
            7 => s.push_str("foo=\"abc"),
            _ => (),
        }
        let result = ffi::lo_defects_decode(
            s.as_bytes(),
            &mut ev,
            &mut text,
            &mut rows,
            &mut dst,
            &mut fields,
        )
        .unwrap();
        match toml::from_str::<Table>(&s) {
            Ok(t) => {
                assert_eq!(result, t.defect.len() as i64 + 1, "{i}: {s}");
                for (j, d) in t.defect.iter().enumerate() {
                    for (k, v) in [
                        Some(&d.id),
                        Some(&d.class),
                        Some(&d.platform),
                        Some(&d.unit),
                        Some(&d.seed),
                        Some(&d.expect),
                        d.awaited.as_ref(),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let w = fields[j * 7 + k];
                        let a = (w >> 32) as usize;
                        let actual = (w != u64::MAX)
                            .then(|| std::str::from_utf8(&dst[a..a + w as u32 as usize]).unwrap());
                        assert_eq!(v.map(String::as_str), actual, "{i}: {s}");
                    }
                }
            }
            Err(e) => {
                assert!(result < 0, "{i}: {s}");
                assert_eq!(
                    e.to_string().as_bytes(),
                    &dst[..(-result) as usize],
                    "{i}: {s}: {} vs {}",
                    e,
                    String::from_utf8_lossy(&dst[..(-result) as usize])
                );
            }
        }
        count += 1;
    }
    println!("{count}");
}
