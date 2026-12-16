fn encode(term: Result<Option<Dimension>, env::EnvRefusal>, name: &str) -> u32 {
    match term {
        Err(e) => e as u32 + 1,
        Ok(None) => 0,
        Ok(Some(Dimension::Env(e, _))) => 0x05000000 | ((e as u32) << 8),
        Ok(Some(Dimension::Region(r, e, _))) => 0x06000000 | ((r as u32) << 16) | ((e as u32) << 8),
        Ok(Some(Dimension::Segment(v, x, y, _))) => {
            0x07000000 | ((v as u32) << 16) | ((y as u32) << 8) | x as u32
        }
        Ok(Some(Dimension::Compare(_))) => {
            0x09000000 | ((env::TitleBarVar::from_name(name).unwrap() as u32) << 16)
        }
        other => panic!("{other:?}"),
    }
}
fn term_code(term: k::KsEnvTerm) -> u32 {
    match term.tag {
        0 => 0x05000000 | term.edge << 8,
        1 => 0x07000000 | term.variable << 16 | term.y << 8 | term.x,
        2 => 0x06000000 | term.region << 16 | term.edge << 8,
        3 => 0x09000000 | term.variable << 16,
        u32::MAX => term.region,
        _ => panic!("invalid K term {term:?}"),
    }
}
fn environment(rng: &mut Rng, i: u32, num: &str) {
    browser(i);
    if i == 500_000 {
        env::link()
    }
    let cell = format!(
        "{}{}{}{}",
        rng.ws(),
        num,
        rng.pick(&["ch", "lh", "CH", "lH", "lh ", " ch", "", "px", "ch\0"]),
        rng.ws()
    );
    assert_eq!(
        cells::parse(&cell).map(f32::to_bits).unwrap_or(u32::MAX),
        k::ks_style_cells_parse(cell.as_bytes()).unwrap(),
        "cells {i} {cell:?}"
    );
    let prefix = rng.pick(&[
        "viewport-segment-",
        "viewport-segment-",
        "viewport-segment-",
        "safe-area-inset-",
        "-exact-layout-margins-inset-",
        "-exact-safe-area-corners-inset-",
        "titlebar-area-",
        "-exact-readable-content-inset-",
        "--exact-layout-margins-inset-",
        "",
    ]);
    let tail = rng.pick(&[
        "bottom", "top", "x", "y", "left", "height", "width", "right", "", "Right", "\0",
    ]);
    let index = |r: &mut Rng| match r.word() % 4 {
        0 => (r.word() % 19).to_string(),
        1 => format!("+{:04}", r.word() % 16),
        _ => r
            .pick(&[
                "0",
                "-1",
                "+",
                "15",
                "16",
                "4294967296",
                "+++",
                "11.2",
                "",
                "00001",
                "\t",
                "٢",
                "99999z",
            ])
            .to_string(),
    };
    let name = format!("{prefix}{tail}");
    extra(rng, i, &name, &cell);
    let mut body = name.clone();
    if i == 0 {
        body.push_str(&"(".repeat(4096))
    }
    for _ in 0..rng.word() % 5 {
        body.push_str(rng.pick(&[" ", " ", " ", "\n", "\u{2000}", "\t"]));
        body.push_str(&index(rng))
    }
    let value = format!(
        "{}{}{}{}{}{}",
        rng.ws(),
        rng.pick(&["env(", "env(", "env(", "env(", "env(env(", "ENV(", "var("]),
        rng.ws(),
        body,
        rng.pick(&[")", ")", ")", "", " ))", ")\0"]),
        rng.ws()
    );
    let expected = encode(env::parse(&value), &name);
    assert_eq!(
        expected,
        k::ks_style_env_parse(value.as_bytes(), env::linked()).unwrap(),
        "env {i} {value:?}"
    );
    let term = k::ks_env_term(expected, false).unwrap();
    let projected = term_code(term);
    let state = u32::from(env::linked());
    assert_eq!(
        expected,
        term_code(k::ks_env_parse_term(value.as_bytes(), state, false).unwrap()),
        "optional term {i} {value:?}"
    );
    let required = encode(
        exact_kernel_style::style::probe_term(&value).map(Some),
        &name,
    );
    assert_eq!(
        required,
        term_code(k::ks_env_parse_term(value.as_bytes(), state, true).unwrap()),
        "required term {i} {value:?}"
    );
    assert_eq!(expected, projected, "term {i} {value:?}");
    assert_eq!(
        env::reads_local_region(&value),
        k::ks_style_env_reads_local_region(value.as_bytes()).unwrap(),
        "local {i} {value:?}"
    );
    assert_eq!(
        env::Edge::from_name(tail).map_or(u32::MAX, |x| x as u32),
        k::ks_edge_from_name(tail.as_bytes()).unwrap()
    );
    assert_eq!(
        env::Region::from_name(&name).map_or(u32::MAX, |(r, e)| ((r as u32) << 8) | e as u32),
        k::ks_region_from_name(name.as_bytes()).unwrap()
    );
    assert_eq!(
        env::TitleBarVar::from_name(&name).map_or(u32::MAX, |x| x as u32),
        k::ks_title_bar_var_from_name(name.as_bytes()).unwrap()
    );
    assert_eq!(
        env::SegmentVar::from_name(tail).map_or(u32::MAX, |x| x as u32),
        k::ks_segment_var_from_name(tail.as_bytes()).unwrap()
    );
}
fn extra(rng: &mut Rng, i: u32, name: &str, cell: &str) {
    use exact_kernel_style::{error::StyleValueError, style, StyleId, StyleValue};
    let (x, y) = ((rng.word() % 19) as u8, (rng.word() % 18) as u8);
    let kind = if i % 2 == 0 {
        rng.word() as u8
    } else {
        (rng.word() % 10 + 6) as u8
    };
    let decode = match style::probe_decode(kind, 1., x, y) {
        None => u32::MAX,
        Some(Dimension::Segment(v, a, b, 1.)) if (a, b) == (x, y) => v as u32,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        decode,
        k::ks_env_decode(kind.into(), x.into(), y.into(), env::linked()).unwrap(),
        "decode {i} {kind} {x} {y}"
    );
    let wire = k::ks_env_wire_segment(
        u32::from(env::linked()),
        kind.into(),
        1f32.to_bits(),
        x.into(),
        y.into(),
    )
    .unwrap();
    if decode == u32::MAX {
        assert_eq!(wire.tag, 10, "wire refusal {i} {kind} {x} {y}");
    } else {
        assert_eq!(
            (wire.tag, wire.kind, wire.aBits, wire.x, wire.y),
            (7, decode, 1f32.to_bits(), x.into(), y.into()),
            "wire {i} {kind} {x} {y}"
        );
    }
    let a = x.to_string();
    let b = y.to_string();
    let idx = [a.as_str(), b.as_str(), "3"];
    let count = rng.word() % 4;
    let answer = encode(
        style::probe_named(name, &idx[..count as usize]).map(Some),
        name,
    );
    assert_eq!(
        answer,
        k::ks_env_named(
            name.as_bytes(),
            a.as_bytes(),
            b.as_bytes(),
            count,
            env::linked()
        )
        .unwrap(),
        "named {i} {name:?} {idx:?}"
    );
    assert_eq!(
        answer,
        term_code(
            k::ks_env_named_term(
                name.as_bytes(),
                a.as_bytes(),
                b.as_bytes(),
                count,
                u32::from(env::linked())
            )
            .unwrap()
        ),
        "named term {i} {name:?} {idx:?}"
    );
    let id = StyleId::ALL[(rng.word() as usize) % StyleId::ALL.len()];
    let mut buf = [0; 192];
    let got = k::ks_style_cells_of(id as u32, true, cell.as_bytes(), &mut buf).unwrap();
    let expected = match cells::of(id, &StyleValue::Text(cell.to_owned().into())) {
        Ok(None) => 0,
        Ok(Some(StyleValue::Number(n))) => (1u64 << 32) | ((n as f32).to_bits() as u64),
        Ok(Some(StyleValue::Text(s))) => {
            assert_eq!(s.as_bytes(), &buf[..s.len()], "of {i} {id:?} {cell:?}");
            (2u64 << 32) | s.len() as u64
        }
        Err(StyleValueError::WrongKind { style, expected }) => {
            assert_eq!(style, id);
            match expected {
                "no length: `ch` and `lh` are lengths" => 3u64 << 32,
                "px: `ch` and `lh` are not built on this row" => 4u64 << 32,
                "a nonnegative length" => 5u64 << 32,
                _ => panic!("{expected}"),
            }
        }
        other => panic!("{other:?}"),
    };
    assert_eq!(expected, got, "of {i} {id:?} {cell:?}");
    let mut raw = k::KsStyleValue {
        tag: 1,
        ..Default::default()
    };
    let mut err = k::KsError::default();
    let mut out = [0; 192];
    let rc = k::ks_cells_convert(id as u32, &mut raw, cell.as_bytes(), &mut out, &mut err).unwrap();
    let projected = match rc >> 32 {
        0 => 0,
        1 => {
            assert_eq!(raw.tag, 0);
            (1u64 << 32) | ((f64::from_bits(raw.bits) as f32).to_bits() as u64)
        }
        2 => {
            let n = rc as u32 as usize;
            assert_eq!(&out[..n], &buf[..n], "typed {i} {id:?} {cell:?}");
            rc
        }
        3 => {
            assert_eq!(
                (err.domain, err.tag, err.row),
                (3, 0, id as u32),
                "typed error {i} {id:?} {cell:?}"
            );
            (err.detail as u64) << 32
        }
        _ => panic!("typed {i} {id:?} {cell:?}"),
    };
    assert_eq!(expected, projected, "typed {i} {id:?} {cell:?}");
}

fn browser(i: u32) {
    let mut r = Rng(0x5ba771813139278f ^ i as u64);
    let prefix = r.pick(&[
        "-exact-",
        "\\2d exact-",
        "-\\65 xact-",
        "-\\000065xact-",
        "-\\45 xact-",
    ]);
    let region = r.pick(&[
        "layout-margins",
        "safe-area-corners",
        "readable-content",
        "layout-margins-corners",
        "readable-content-corners",
    ]);
    let side = r.pick(&[
        "left",
        "right",
        "top",
        "bottom",
        "\\6c eft",
        "Left",
        "ri\\67 ht",
        "top0",
        "t\\6f p",
        "x",
    ]);
    let before = r.pick(&[
        "env(", "[", "{(", "url(", "URL( ", "@", "#", "1.5e+4", "1.", "/*", "'", "\"", "var(-",
        " ", "\n\r", "ß", "-->", "<!--", " + ",
    ]);
    let after = r.pick(&[
        "", "(", ")", " )", "'", "\"", "*/", " ]", "\\", "-", "\0", "\n", ",2px)",
    ]);
    let text = format!(
        "{before}{prefix}{region}-inset-{side}{after} env(-exact-layout-margins-inset-top)"
    );
    let want = exact_kernel_style::style::probe_browser(&text);
    let mut dst = [0; 512];
    let mut stack = [0; 256];
    let n = k::ks_style_env_browser_css(text.as_bytes(), &mut stack, &mut dst).unwrap();
    assert_eq!(want.len() as u64, n, "browser {i} {text:?} {want:?}");
    assert_eq!(want.as_bytes(), &dst[..n as usize], "browser {i} {text:?}");
    dst.fill(0);
    stack.fill(0);
    let n = k::ks_env_emit_regions(text.as_bytes(), &mut stack, &mut dst).unwrap();
    assert_eq!(want.len() as u64, n, "linked browser {i} {text:?}");
    assert_eq!(
        want.as_bytes(),
        &dst[..n as usize],
        "linked browser {i} {text:?}"
    );
}
