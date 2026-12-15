fn surface_generated() -> usize {
    use exact_terminal::{PixelFormat, RasterMode, ScaleFit};
    let names = include_str!("../tests/tui_integration.rs");
    let contract = names
        .split_once("let contract_src = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let path = std::env::temp_dir().join("lookup.contract");
    std::fs::write(&path, contract).unwrap();
    let plan = contract::compile_path_terminal(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let mut keys = String::new();
    let mut rows = Vec::new();
    for row in &plan.sources {
        keys.push_str(plan.str(row.name));
        rows.extend([
            keys.len() as u32,
            row.params.start,
            row.params.len,
            row.ty.0,
        ]);
    }
    let params: Vec<_> = plan.source_params.iter().map(|p| p.ty.0).collect();
    let mut result = vec![0; params.len() + 1];
    let atoms = [
        "rgb",
        "rgb24",
        "rgba",
        "rgba32",
        "sextant",
        "sextants",
        "halfblock",
        "half-block",
        "blocks",
        "quadrant",
        "quadrants",
        "braille",
        "ascii",
        "shape",
        "shapes",
        "ansi",
        "mosaic",
        "art",
        "artistic",
        "contain",
        "cover",
        "stretch",
        "getFeed",
        "getMeta",
        "runBurst",
        "requestQuit",
        "雪",
        "\0",
        "",
        " ",
        "rgb24 ",
        "\n",
        "🎨",
    ];
    let mut seed = 0x4552_1133u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed.rotate_left(11) as usize
    };
    let mut raw = Vec::new();
    let mut dst = [0u8; 256];
    let mut total = 0;
    for i in 0..1_000_000 {
        raw.clear();
        raw.extend(atoms[next() % atoms.len()].as_bytes());
        match i % 7 {
            0 => raw.push((i >> 3) as u8),
            1 => raw.extend(atoms[next() % atoms.len()].as_bytes()),
            2 if !raw.is_empty() => {
                let p = next() % raw.len();
                raw[p] = next() as u8;
            }
            3 => raw.truncate(next() % (raw.len() + 1)),
            _ => (),
        }
        let text = std::str::from_utf8(&raw);
        let n = ffi::tui_wire_emit(2, 0, &raw, &mut dst).unwrap();
        if let Ok(s) = text {
            let want = exact_plan::Value::str(s).to_bytes();
            assert_eq!(n as usize, want.len(), "{i} {raw:?}");
            assert_eq!(&dst[..n as usize], want, "{i} {raw:?}");
        } else {
            assert_eq!(n, u32::MAX, "{i} {raw:?}");
        }
        let n = ffi::tui_signature(keys.as_bytes(), &rows, &params, &raw, &mut result).unwrap();
        if let Ok(s) = text {
            match exact_tui_stub::wire::source_signature(&plan, s) {
                Some((args, ret)) => {
                    assert_eq!(n as usize, args.len() + 1, "{i} {raw:?}");
                    assert_eq!(result[0], ret.0, "{i} {raw:?}");
                    for (j, a) in args.iter().enumerate() {
                        assert_eq!(result[j + 1], a.0, "{i} {raw:?}");
                    }
                }
                None => assert_eq!(n, 0, "{i} {raw:?}"),
            }
        } else {
            assert_eq!(n, u32::MAX, "{i} {raw:?}");
        }
        for (slot, title) in ["pixel format", "raster mode", "fit"].iter().enumerate() {
            let mut fields = [0; 5];
            let n = ffi::tui_frame(
                5,
                1.0,
                1.0,
                4,
                1 << slot,
                &raw,
                &raw,
                &raw,
                &mut fields,
                &mut dst,
            )
            .unwrap();
            let Ok(s) = text else {
                assert_eq!(n, u32::MAX, "{i} {raw:?}");
                continue;
            };
            let code = match slot {
                0 => PixelFormat::parse(s).map(|v| v as u64 + 1),
                1 => RasterMode::parse(s).map(|v| v as u64 + 1),
                _ => ScaleFit::parse(s).map(|v| v as u64 + 1),
            };
            if let Some(tag) = code {
                assert_eq!((n, fields[2 + slot]), (0, tag), "{i} {raw:?}");
            } else {
                let err = format!("invalid {title} `{s}`");
                assert_eq!(n as usize, err.len(), "{i} {raw:?}");
                assert_eq!(&dst[..n as usize], err.as_bytes(), "{i} {raw:?}");
            }
        }
        total += 1;
    }
    total
}
