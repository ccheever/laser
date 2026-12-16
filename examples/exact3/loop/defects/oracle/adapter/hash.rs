fn lo_digest(data: &[u8]) -> String {
    if bypass("digest") {
        return String::new();
    }
    written(|dst| ffi::lo_defects_digest(data, dst).unwrap())
}

fn decode(data: &str) -> Result<Table, String> {
    if bypass("decode") {
        return Err("bypass".into());
    }
    let mut n = 1024usize;
    loop {
        let mut events = vec![0; n];
        let mut text = vec![0; n];
        let mut rows = vec![0; n];
        let mut dst = vec![0; n];
        let mut fields = vec![0; n];
        let result = ffi::lo_defects_decode(
            data.as_bytes(),
            &mut events,
            &mut text,
            &mut rows,
            &mut dst,
            &mut fields,
        )
        .unwrap();
        if result < 0 {
            return Err(String::from_utf8(dst[..(-result) as usize].to_vec()).unwrap());
        }
        if result == 0 {
            assert!(n < u32::MAX as usize);
            n = n.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        let defect = fields[..(result as usize - 1) * 7]
            .chunks_exact(7)
            .map(|w| {
                let field = |i: usize| view(&dst, w[i]).to_owned();
                Defect {
                    id: field(0),
                    class: field(1),
                    platform: field(2),
                    unit: field(3),
                    seed: field(4),
                    expect: field(5),
                    awaited: (w[6] != u64::MAX).then(|| field(6)),
                }
            })
            .collect();
        return Ok(Table { defect });
    }
}
