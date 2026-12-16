fn history_trials() -> usize {
    use exact_loop::hourly::cli_prior::Reader;
    let mut seed = 710419u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let mut count = 0;
    let options = [None, Some("a"), Some(""), Some("b"), Some("δ")];
    let names = ["true", "false", "true", "δ", ""];
    while count < trials() {
        let mut bytes = String::new();
        let mut pack = |arg: Option<&str>| {
            arg.map_or(u64::MAX, |arg| {
                let pos = bytes.len();
                bytes.push_str(arg);
                ((pos as u64) << 32) | arg.len() as u64
            })
        };
        let mut lines = String::new();
        let mut rows = vec![];
        for _ in 0..(next() >> 32) % 38 {
            let cmd = names[(next() >> 32) as usize % names.len()];
            let prep = options[(next() >> 32) as usize % options.len()];
            let duration = [0.0f64, -0.0, 2.0, 5.0, 0.125, 86400.0][(next() >> 32) as usize % 6];
            let kind = (next() >> 32) & 1;
            let evidence = if kind == 0 { "measured" } else { "apportioned" };
            let line = json!({"command":cmd,"build_prepare":prep,"seconds":duration,
                            "build_seconds":0.0,"evidence":evidence});
            lines.push_str(&line.to_string());
            lines.push('\n');
            rows.extend([pack(Some(cmd)), pack(prep), duration.to_bits(), 0, kind]);
        }
        let reader = Reader::new(&lines);
        let keys: Vec<_> = options.iter().map(|p| pack(*p)).collect();
        let tags: Vec<_> = names.iter().map(|c| pack(Some(c))).collect();
        for _ in 0..128 {
            let command = (next() >> 32) as usize % names.len();
            let prep = (next() >> 32) as usize % keys.len();
            let tool = (next() >> 32) as usize % keys.len();
            let measured = match next() >> 61 {
                0 => None,
                1 => Some(u64::MAX),
                2 => Some(1 << 63),
                _ => Some(next()),
            };
            let reference = reader.lookup(names[command], options[prep], options[tool], measured);
            let mut answer = [0];
            let ok = k::lo_cli_previous(
                bytes.as_bytes(),
                &rows,
                tags[command],
                keys[prep],
                keys[tool],
                measured.unwrap_or_default(),
                &mut answer,
            )
            .unwrap();
            assert!(
                ok && answer[0] == reference,
                "{lines} {command} {prep} {tool} {measured:?} {answer:?} {reference}"
            );
            count += 1;
            if count == trials() {
                break;
            }
        }
    }
    count
}
