#[test]
fn web_active_generated_bytes() {
    let mut seed = 0x3c9a7d12u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let (mut ok, mut bad, mut words) = (0, 0, 0u64);
    for case in 0..1_000_000 {
        let mut data = [0; 48];
        for b in &mut data {
            *b = next() as u8;
        }
        if case & 1 == 1 {
            for b in &mut data {
                *b %= 64;
            }
        }
        let data = &data[..next() as usize % 49];
        let mut cursor = [0; 2];
        let mut row = [0; 6];
        for item in exact_plan::bytecode::instructions(data) {
            let status = k::plan_code_iter(data, &mut cursor, &mut row).unwrap();
            match item {
                Ok(i) => {
                    assert_eq!(status, 1, "case {case}");
                    assert_eq!(
                        row,
                        [
                            i.pc as u64,
                            i.op as u64,
                            i.args[0],
                            i.args[1],
                            i.args[2],
                            i.number.to_bits()
                        ],
                        "case {case}"
                    );
                    words += 1;
                }
                Err(e) => {
                    assert_eq!((status, row[0]), (2, e.pc as u64), "case {case}");
                }
            }
        }
        assert_eq!(k::plan_code_iter(data, &mut cursor, &mut row).unwrap(), 0);
        if cursor[1] == 0 {
            ok += 1
        } else {
            bad += 1
        }
    }
    std::fs::write(
        std::env::var_os("BYTE_OUTPUT").unwrap(),
        format!("{ok} {bad} {words}"),
    )
    .unwrap();
}
