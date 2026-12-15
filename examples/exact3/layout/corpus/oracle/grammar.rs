mod k {
    include!(concat!(env!("LC_LIB"), "/corpus.rs"));
}
fn main() {
    let mut seed = 0x1186_0003_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut counts = [[0usize; 2]; 3];
    let samples = [
        "0",
        "-0",
        "-1",
        "65536",
        "2147483647",
        "-2147483648",
        "2147483648",
        "-2147483649",
        "65535",
        "1.0",
        "1e-1",
        "1e0",
        "00",
        "null",
        "true",
        "[]",
        "{}",
        "\"1\"",
        "",
        "-",
        "-0.0",
        "0.01",
    ];
    let mut dst = Vec::new();
    let names: Vec<_> = ranges::CORPORA.iter().map(ToString::to_string).collect();
    for i in 0..1_000_000 {
        let n = next();
        let val = match n % 4 {
            0 => (next() as i32).to_string(),
            1 => (next() as u16).to_string(),
            _ => samples[next() as usize % samples.len()].to_owned(),
        };
        let mut rows = format!("[[1,-2,3,4,5,{val}]]").into_bytes();
        let mut pair = format!("[{val},11]").into_bytes();
        let mut name = names[next() as usize % names.len()].as_bytes().to_vec();
        for data in [&mut rows, &mut pair, &mut name] {
            let at = next() as usize % (data.len() + 1);
            match next() % 13 {
                0 => data.truncate(at),
                1 => data.insert(at, i as u8),
                2 => data.extend_from_slice(b"\r\n"),
                3 => {
                    data.splice(at..at, b" \t\n".iter().copied());
                }
                4 => {
                    data.splice(at..at, b"[],".iter().copied());
                }
                5 if i % 1024 == 0 => {
                    data.splice(at..at, std::iter::repeat_n(b'[', 129));
                }
                6 if i % 2048 == 0 => data.extend_from_slice(&[b' '; 4096]),
                7 if at < data.len() => data[at] = (next() >> 24) as u8,
                8 if data.len() > 12 => {
                    data.splice(1..1, b"[1,2,3,4,5,6],".iter().copied());
                }
                _ => {}
            }
        }
        let expected = serde_json::from_slice::<Vec<[i32; 6]>>(&rows).ok();
        dst.resize(rows.len(), 0);
        let used = k::lc_box_page_read(&rows, &mut dst).unwrap();
        assert_eq!(
            expected.as_ref().map_or(-2, |v| v.len() as i64),
            used,
            "{i} rows {rows:?}"
        );
        if let Some(ref v) = expected {
            assert_eq!(&dst[..6 * v.len()], v.as_flattened(), "{i} {rows:?}");
        }
        counts[0][expected.is_some() as usize] += 1;
        let expected = serde_json::from_slice::<[u16; 2]>(&pair)
            .ok()
            .map(|p| p.map(u32::from));
        let mut out = [0; 2];
        assert_eq!(
            expected,
            k::lc_scroll_hosts_parse_gutters(&pair, &mut out)
                .unwrap()
                .then_some(out),
            "{i} gutters {pair:?}"
        );
        counts[1][expected.is_some() as usize] += 1;
        let id = k::lc_ranges_selected(&name).unwrap();
        let answer = std::str::from_utf8(&name).ok().map(ranges::selected);
        assert_eq!(
            ranges::CORPORA.get(id as usize),
            answer.as_ref().and_then(|v| v.as_ref().ok()),
            "{i} {name:?}"
        );
        if let Some(Err(ref e)) = answer {
            let mut txt = vec![0; e.len()];
            assert_eq!(
                k::lc_ranges_error(&name, &mut txt).unwrap(),
                e.len() as i64,
                "{i} {name:?}"
            );
            assert_eq!(e.as_bytes(), txt, "{i} {name:?}");
        }
        counts[2][(id != u32::MAX) as usize] += 1;
    }
    println!(
        "{}",
        serde_json::json!({"rows":counts[0],"gutters":counts[1],"selected":counts[2]})
    );
}
