// The original module's private readers, extracted verbatim by prepare.py.
use exact_svg_parse as svg;
include!(env!("LOWER"));

fn lengths(i: u32, x: u32) {
    let word = match i % 9 {
        0 => format!(" -{x}e-{}px ", x % 52),
        1 => format!("{i}e+{}px", x % 70),
        2 => format!("{i}.{}PX", x % 100),
        3 => format!("\u{2002}.{x}\u{3000}"),
        4 => format!("0.{i}e{:+}", (x % 120) as i32 - 60),
        5 => format!("{x}\0"),
        6 => format!("+{x}px"),
        _ => format!("{x}"),
    };
    let got = ffi::vector_length(word.as_bytes()).unwrap();
    assert_eq!(
        got,
        length(Value::Str(&word))
            .map(f32::to_bits)
            .unwrap_or(u32::MAX),
        "length {i} {word:?}"
    );
    let sep = [" ", ",", "\t", "\n", " , ", "\u{b}", "", "\u{2003}"][((x >> 10) % 8) as usize];
    let w = x % 1000;
    let bounds = if i % 5 == 0 {
        format!("0 0 {word} 1")
    } else {
        format!("-{i}{sep}0{sep}{w}{sep}{}", x % 200)
    };
    let mut out = [0; 255];
    let n = ffi::vector_lengths(bounds.as_bytes(), false, &mut out).unwrap();
    let expected = view_box(&bounds).map(|v| [v.x, v.y, v.width, v.height].map(f32::to_bits));
    assert_eq!(
        (n == 4).then(|| <[u32; 4]>::try_from(&out[..4]).unwrap()),
        expected,
        "box {i} {bounds:?}"
    );
    assert!(n == 4 || n == 255, "box status {i} {bounds:?}");
    let dash = match i % 1000 {
        0..=5 => "1 ".repeat([127, 128, 129, 254, 255, 256][(i % 1000) as usize]),
        6 => "0 ".repeat(300),
        7 => "none".into(),
        _ => format!("{w}{sep}{word}{sep}{}px", x % 120),
    };
    let n = ffi::vector_lengths(dash.as_bytes(), true, &mut out).unwrap();
    let expected =
        dashes(&dash).map(|values| values.into_iter().map(f32::to_bits).collect::<Vec<_>>());
    assert_eq!(
        (n != 255).then(|| &out[..n as usize]),
        expected.as_deref(),
        "dashes {i} {dash:?}"
    );
    let pos = ["Min", "Mid", "Max", "min", ""];
    let pair = format!(
        "x{}Y{}",
        pos[(x % 5) as usize],
        pos[((x >> 8) % 5) as usize]
    );
    let name = if i % 8 == 0 { "none" } else { &pair };
    let mode = ["slice", "meet", "", "slice extra", "?"][(i % 5) as usize];
    let spaces = [" ", "\n", "\u{2002}", "\t", "\u{a0}", "\r"];
    let prefix = (0..8)
        .map(|j| spaces[((x >> (3 * j)) % 6) as usize])
        .collect::<String>();
    let text = format!("{prefix}{name}{sep}{mode}");
    let expected = aspect(&text).map_or(255, |(align, slice)| {
        let code = match align {
            Align::None => 0,
            Align::Fit(a, b) => 1 + a + 3 * b,
        };
        u32::from(code) + if slice { 16 } else { 0 }
    });
    assert_eq!(
        ffi::vector_aspect(text.as_bytes()).unwrap(),
        expected,
        "aspect {i} {text:?}"
    );
}

fn svg_cases(i: u32, x: u32, rows: &mut [u32], cmd: &mut [u32], dst: &mut [u32], bytes: &mut [u8]) {
    let n = x % 1000;
    let transform = match i % 8 {
        0 => format!("translate({n}, {i}) scale(2 .5)"),
        1 => format!("rotate({n},1,2)"),
        2 => format!("skewX({n})"),
        3 => format!("matrix(1 2 3 4 {i} {n})"),
        4 => format!("scale({n}"),
        5 => format!("translate({n}px)"),
        6 => format!("rotate(-{i}) translate(.{n})"),
        _ => format!("translate({n}) scale(1e40)"),
    };
    let actual = ffi::vector_transform(transform.as_bytes(), rows, dst).unwrap();
    let expected = match svg::TransformList::parse(&transform) {
        Some(t) if t.is_finite() => {
            let matrix = t.matrix();
            if matrix == svg::transform::IDENTITY {
                1
            } else {
                assert_eq!(
                    dst[..6],
                    matrix.map(f32::to_bits),
                    "matrix {i} {transform:?}"
                );
                2
            }
        }
        _ => 0,
    };
    assert_eq!(actual, expected, "transform {i} {transform:?}");
    let d = match i % 10 {
        0 => format!("M{n} {i} Q1 2 3 4T4 5Z"),
        1 => format!("M{n} 1C2 3 4 5 6 7S8 9 10 11"),
        2 => format!("M1 2 A{n} 3 45 0 1 10 20"),
        3 => format!("m{n} 2h3v.4 z"),
        4 => format!("M1 0L{n} 4e"),
        5 => format!("M{n} 0A3 4 0 2 1 5 6"),
        6 => format!("L{n} 2"),
        7 => format!("M1 2Z \n l{x} 2"),
        _ => format!("M{n} {i} L .{x},-1"),
    };
    let got = ffi::vector_path_data(d.as_bytes(), rows, cmd, dst).unwrap();
    let parsed = svg::parse_d_whole(&d);
    assert_eq!(
        got as u32,
        if parsed.is_some() { 0 } else { 34 },
        "path {i} {d:?}"
    );
    let mut expected = vec![0];
    for seg in parsed.unwrap_or_else(|| svg::parse_d(&d)).0 {
        expected[0] += 1;
        match seg {
            svg::Seg::Move(a, b) => expected.extend([0, a.to_bits(), b.to_bits()]),
            svg::Seg::Line(a, b) => expected.extend([1, a.to_bits(), b.to_bits()]),
            svg::Seg::Cubic(a, b, c, d, e, f) => {
                expected.push(2);
                expected.extend([a, b, c, d, e, f].map(f32::to_bits));
            }
            svg::Seg::Close => expected.push(3),
        }
    }
    assert_eq!(&dst[..(got >> 32) as usize], expected, "path {i} {d:?}");
    let paths = match i % 11 {
        0 => String::new(),
        1 => format!("{d};"),
        2 => format!(";{d}"),
        3 => format!("{d};M0 0L1 1"),
        _ => d,
    };
    let bounds = if i % 17 == 0 {
        "0 0 0 1"
    } else {
        "0 0 100 100"
    };
    let even = i % 2 == 0;
    let actual =
        ffi::vector_template(bounds.as_bytes(), paths.as_bytes(), even, rows, cmd, dst).unwrap();
    match exact_vector::lower::template(bounds, &paths, even) {
        Ok(v) => {
            assert_eq!(actual as u32, 0, "template {i} {paths:?}");
            let size = ffi::vector_try_encode(&dst[..(actual >> 32) as usize], bytes).unwrap();
            assert_eq!(size as u32, 0, "template tape {i} {paths:?}");
            assert_eq!(
                &bytes[..(size >> 32) as usize],
                encode(&v),
                "template {i} {paths:?}"
            );
        }
        Err(msg) => {
            let n = ffi::vector_template_error(actual as u32, bytes).unwrap();
            assert_eq!(
                &bytes[..n as usize],
                msg.as_bytes(),
                "template failure {i} {paths:?}"
            );
        }
    }
}

pub fn grammar() {
    let mut rows = vec![0; 4096];
    let mut cmd = vec![0; 4096];
    let mut dst = vec![0; 4096];
    let mut bytes = vec![0; 4096];
    let mut count = 0;
    let mut x = 0x1134321u32;
    for i in 0..1_000_000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        lengths(i, x);
        svg_cases(i, x, &mut rows, &mut cmd, &mut dst, &mut bytes);
        count += 1;
    }
    println!(
        "{count} generated inputs each: length aspect viewBox dashes transform path_data template"
    );
}
