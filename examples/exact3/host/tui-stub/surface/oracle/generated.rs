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
        let mut tokens = [0];
        let mut spans = [0];
        let stored = ffi::tui_surface_store(
            9,
            i as u32,
            &raw,
            &mut tokens,
            &mut spans,
            &mut dst[..raw.len()],
        )
        .unwrap();
        assert_eq!(stored, text.is_ok(), "{i} {raw:?}");
        if stored {
            assert_eq!(tokens[0], (9u64 << 32) | i as u64);
            assert_eq!(spans[0], raw.len() as u64);
            assert_eq!(&dst[..raw.len()], raw, "{i} {raw:?}");
        } else {
            assert_eq!((tokens, spans), ([0], [0]));
        }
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

// The lead's joint comparator links the scalar archive alone.
fn args_generated() -> usize {
    generated_arguments(|_, _, _, _| {})
}

fn generated_arguments(check_message: impl Fn(usize, &[u8], u32, &ArgAnswer)) -> usize {
    use exact_plan::Value as V;
    let mut seed = 0x65efb90bu32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed.rotate_left(9) as usize
    };
    let mut raw = Vec::new();
    let mut heads = [0; 160];
    let mut data = [0; 160];
    let mut text = [0; 256];
    let mut progress = [0; 4];
    let mut total = 0;
    for i in 0..1_000_000 {
        raw.clear();
        let mut arity = 1;
        match i % 12 {
            0 => raw.push((i / 12) as u8),
            1 => {
                raw.push(0);
                raw.extend((((next() as u64) << 32) | next() as u64).to_le_bytes())
            }
            2 => {
                raw.push(1);
                raw.push(next() as u8)
            }
            3 => {
                let len = next() % 33;
                raw.push(2);
                raw.extend((len as u32).to_le_bytes());
                for _ in 0..len {
                    raw.push(next() as u8)
                }
            }
            4 => raw.extend(
                V::str(
                    [
                        "",
                        "\0",
                        "🚆",
                        "0123456789abcd",
                        "0123456789abcde",
                        "é\nBeta long string with text",
                    ][next() % 6],
                )
                .to_bytes(),
            ),
            5 => {
                raw.resize(next() % 68, 5);
                raw.push(3)
            }
            6 => {
                raw.push([2, 6, 7][next() % 3]);
                let count = [0, 1, 2, 67_108_863, 67_108_864, 67_108_865, u32::MAX][next() % 7];
                raw.extend(count.to_le_bytes());
            }
            _ => {
                arity = (next() % 6) as u32;
                let values = (0..arity)
                    .map(|_| match next() % 6 {
                        0 => V::Option(None),
                        1 => V::Option(Some(std::rc::Rc::new(V::str("a🚆\n")))),
                        2 => V::Number(next() as f64),
                        3 => V::record(vec![V::Unit, V::Bool(next() % 2 == 1), V::str("repeat")]),
                        4 => V::list(vec![V::str("repeat"), V::str("repeat")]),
                        _ => V::list(vec![]),
                    })
                    .collect();
                raw.extend(V::list(values).to_bytes());
                match i % 12 {
                    7 => raw.truncate(next() % (raw.len() + 1)),
                    8 => {
                        let at = next() % raw.len();
                        raw[at] = next() as u8
                    }
                    9 => arity = next() as u32 % 6,
                    10 => raw.push(255),
                    _ => (),
                }
            }
        }
        let stock = arg_answer(&raw, arity);
        check_message(i, &raw, arity, &stock);
        let rc =
            ffi::tui_args(&raw, arity, &mut progress, &mut heads, &mut data, &mut text).unwrap();
        assert_eq!(
            (rc, progress),
            (stock.code, stock.progress),
            "{i} {raw:?} arity {arity}"
        );
        if rc == 0 {
            assert_eq!(
                &heads[..stock.heads.len()],
                stock.heads,
                "heads {i} {raw:?}"
            );
            assert_eq!(&data[..stock.data.len()], stock.data, "data {i} {raw:?}");
            assert_eq!(&text[..stock.text.len()], stock.text, "text {i} {raw:?}");
        }
        total += 1;
    }
    total
}

fn float_inputs() -> usize {
    use exact_terminal::{CellFrame, PixelFormat, PixelFrame, RasterMode, ScaleFit};
    let mut count = 0;
    let mut seed = 0x9ea0f6340b18ef65u64;
    let cases = [
        0.0,
        -0.0,
        1.0,
        1.875,
        -1.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::from_bits(0xfff8000000000035),
        4294967295.0,
        9223372036854775808.0,
        18446744073709551616.0,
        f64::MAX,
    ];
    let bytes: std::sync::Arc<[u8]> = vec![0; 12].into();
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = cases
            .get(i)
            .copied()
            .unwrap_or_else(|| f64::from_bits(seed));
        let mut out = [93];
        let ok = ffi::tui_surface_mount(x, &mut out).unwrap();
        assert_eq!(
            ok.then_some(out[0]),
            (x.is_finite() && x >= 0.0).then_some(x as u64),
            "mount {:x}",
            x.to_bits()
        );
        for (w, h) in [(x, 1.0), (1.0, x)] {
            for op in [5, 6] {
                let stock = if op == 5 {
                    PixelFrame::new(
                        w as u32,
                        h as u32,
                        PixelFormat::Rgb24,
                        RasterMode::Sextant,
                        ScaleFit::Contain,
                        bytes.clone(),
                    )
                    .map(|f| [f.width as u64, f.height as u64])
                } else {
                    CellFrame::new(w.max(0.0) as usize, h.max(0.0) as usize, bytes.clone())
                        .map(|f| [f.cols as u64, f.rows as u64])
                };
                let (mut fields, mut dst) = ([0; 5], [0; 192]);
                let n =
                    ffi::tui_frame(op, w, h, 12, 0, &[], &[], &[], &mut fields, &mut dst).unwrap();
                let got = if n == 0 {
                    Ok([fields[0], fields[1]])
                } else {
                    Err(String::from_utf8(dst[..n as usize].to_vec()).unwrap())
                };
                assert_eq!(got, stock, "frame {op} {:x} {:x}", w.to_bits(), h.to_bits());
            }
        }
        let action = ffi::tui_wire_action(true, 0, 0, 0, false, x.to_bits()).unwrap();
        assert_eq!(
            action,
            if x.is_finite() { 0 } else { 17 },
            "reply {:x}",
            x.to_bits()
        );
        if action == 0 {
            let mut out = [0; 9];
            let n = ffi::tui_wire_emit(action, x.to_bits(), &[], &mut out).unwrap();
            assert_eq!(n, 9);
            assert_eq!(
                out.as_slice(),
                exact_plan::Value::Number(x).to_bytes(),
                "reply {:x}",
                x.to_bits()
            );
        }
        count += 1;
    }
    count
}
