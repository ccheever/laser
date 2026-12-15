#[test]
fn generated_reads() {
    let mut rng = Rng(0x1215_1da5_5e12_3456);
    let floats = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MAX,
    ];
    for (op, name) in [
        "read_byte",
        "read_count",
        "read_number",
        "read_str",
        "read_list",
        "read_tag",
    ]
    .into_iter()
    .enumerate()
    {
        let mut ok = 0;
        let mut b = [0u8; 48];
        for i in 0..N {
            for word in b.chunks_mut(8) {
                word.copy_from_slice(&rng.word().to_le_bytes());
            }
            let mut len = rng.n(49);
            if op == 2 && i < floats.len() {
                len = 8;
                b[..8].copy_from_slice(&floats[i].to_le_bytes());
            } else if op == 4 || op == 3 || op == 1 {
                let offset = usize::from(op == 4);
                if i % 7 != 0 {
                    b[0] = 6
                }
                let remain = len.saturating_sub(offset + 4);
                let count = match i % 9 {
                    0 => 0,
                    1 => remain,
                    2 => remain + 1,
                    3 => 1 << 26,
                    4 => (1 << 26) + 1,
                    5 => u32::MAX as usize,
                    _ => rng.n(remain + 1),
                };
                b[offset..offset + 4].copy_from_slice(&(count as u32).to_le_bytes());
                if i % 4 == 0 {
                    for v in &mut b[offset + 4..] {
                        *v &= 127;
                    }
                }
            }
            let d = match i % 6 {
                0 => 64,
                1 => 65,
                2 => usize::MAX,
                _ => rng.n(66),
            };
            let input = &b[..len];
            let (used, expected) = reference_read(input, op as u32, d);
            let row = k::ibx_read(input, op as u32, d as u64).unwrap();
            assert_eq!(row.used as usize, used, "{name} {i} {d} {input:?}");
            let actual = if row.fault == 0 {
                Ok(row.value)
            } else {
                let mut buf = [0xa5; 80];
                let n = k::ibx_read_error(row.fault, row.value, &mut buf).unwrap() as usize;
                assert!(n > 0 && buf[n..].iter().all(|&b| b == 0xa5));
                Err(String::from_utf8(buf[..n].to_vec()).unwrap())
            };
            assert_eq!(actual, expected, "{name} {i} {d} {input:?}");
            ok += usize::from(expected.is_ok());
        }
        report(name, ok, N - ok);
    }
}
