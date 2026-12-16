include!("entries.rs");

fn file_sweep() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let seed = 0x1435e009;
    let mut r = Rng(seed);
    let mut cases = 0;
    let mut appended = 0;
    let (mut absent, mut invalid, mut children, mut sources) = (0, 0, 0, 0);
    for i in 0..1_000_000 {
        let directory = r.choose(2) == 0;
        let depth = r.choose(7);
        let mut name = r
            .pick(&[
                "file",
                "a",
                "Z",
                "app",
                "node_modules",
                "target",
                "dist",
                "assets",
                "strings",
                "subdir",
                ".hidden",
                "a.d",
                "🪐",
                "漢",
                "é",
                "a-a",
                "entry",
            ])
            .as_bytes()
            .to_vec();
        if r.choose(5) == 0 {
            let b = r.choose(255) as u8 + 1;
            if b != b'/' {
                name.push(b)
            }
        }
        name.extend_from_slice(
            r.pick(&["", ".rs", ".d.ts", ".ts", ".tsx", ".TS", ".rs~", "", "", ""])
                .as_bytes(),
        );
        invalid += std::str::from_utf8(&name).is_err() as usize;
        let want = classify(OsStr::from_bytes(&name), depth, directory);
        let mut state = [0; 10];
        state[0] = 9;
        state[1] = depth as u32;
        let mut actual =
            cli_k::cli_grants_check(false, 1, &name, &[], &[], &[], &mut state).unwrap();
        if actual == 10 {
            actual =
                cli_k::cli_grants_check(false, directory as u64, &name, &[], &[], &[], &mut state)
                    .unwrap();
        }
        assert_eq!(want, actual, "{i} {name:?} {depth} {directory}");
        absent += (actual == 9) as usize;
        children += (actual == 8) as usize;
        sources += (actual == 11) as usize;
        let mut bytes = Vec::new();
        let mut paths = Vec::new();
        for j in 0..r.choose(7) + 1 {
            let at = bytes.len();
            bytes.extend_from_slice(
                r.pick(&["a/", "a-b/", "a/d/", "é/", "app/", "root/", "a.d/", ""])
                    .as_bytes(),
            );
            bytes.extend_from_slice(&name);
            bytes.push(b'0' + j as u8);
            paths.extend([at as u32, (bytes.len() - at) as u32]);
        }
        let mut data = vec![0; bytes.len()];
        let mut rows = vec![0; paths.len()];
        let mut cursor = [0, 0];
        for (id, pair) in paths.chunks_exact(2).enumerate() {
            let item = &bytes[pair[0] as usize..][..pair[1] as usize];
            assert_eq!(
                cli_k::cli_grant_path(item, &mut data, &mut rows, &mut cursor).unwrap(),
                id as i64,
                "{i} {item:?}"
            );
            assert_eq!(cursor, [pair[0] + pair[1], id as u32 + 1], "{i} {item:?}");
            appended += 1;
        }
        assert_eq!(bytes, data, "{i} {paths:?}");
        assert_eq!(paths, rows, "{i} {bytes:?}");
        let mut expected: Vec<_> = (0..(paths.len() / 2) as u32).collect();
        expected.sort_by_key(|i| {
            let p = *i as usize * 2;
            Path::new(OsStr::from_bytes(
                &bytes[paths[p] as usize..][..paths[p + 1] as usize],
            ))
        });
        let mut order = vec![0; expected.len()];
        assert_eq!(
            cli_k::cli_grant_order(&data, &rows, &mut order).unwrap(),
            expected.len() as i64
        );
        assert_eq!(expected, order, "{i} {bytes:?} {paths:?}");
        cases += 1;
    }
    println!(
        "seed {seed:08x} entries {cases} skipped {absent} directories {children} sources {sources} invalid {invalid} appended {appended}"
    );
}
