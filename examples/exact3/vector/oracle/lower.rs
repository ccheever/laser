use exact_svg_parse as svg;
include!(env!("LOWER"));

fn lower_values() {
    let mut samples = vec![
        "",
        "none",
        "0",
        "-1",
        "0,-0",
        " -2px ",
        "1 px",
        "1px",
        "1e50",
        "NaN",
        "inf",
        ".12",
        "1,2,3",
        "0 0 +4 8",
        "-1,-2,3,0",
        "0\t0 2 4",
        "0 0 1 1 1",
        "xMinYMax",
        "xMaxYMin slice",
        "none slice",
        "xMidYMid meet",
        "xMaxYMin slice extra",
        "\u{2002}xMinYMid\u{a0}slice",
        "none extra",
        "xMidXMin",
        "xXXXYYyy",
        "xMinYMin",
        "1px, .5, 2.125",
        "1,2,3,-4",
        "5 1px 2px",
        "1e-30",
        "3.4028235e38",
    ];
    for source in [
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/corpus/app.contract"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/arguments/app.contract"
        )),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/refused/app.contract"
        )),
    ] {
        for s in source.split('"').skip(1).step_by(2) {
            if s.len() < 64 {
                samples.push(s);
            }
        }
    }
    for text in [
        "1 ".repeat(127),
        "1 ".repeat(128),
        "1 ".repeat(129),
        "0 ".repeat(260),
    ]
    .iter()
    .map(String::as_str)
    .chain(samples)
    {
        let mut a = vec![];
        a.push(match aspect(text) {
            None => 255,
            Some((align, slice)) => {
                (if slice { 16 } else { 0 })
                    + match align {
                        Align::None => 0,
                        Align::Fit(x, y) => 1 + x + y * 3,
                    }
            }
        });
        if let Some(v) = view_box(text) {
            a.push(1);
            a.extend(words(&[v.x, v.y, v.width, v.height].map(f32::to_bits)));
        } else {
            a.push(0)
        }
        a.extend(
            length(Value::Str(text))
                .map(f32::to_bits)
                .unwrap_or(u32::MAX)
                .to_le_bytes(),
        );
        if let Some(d) = dashes(text) {
            a.push(u8::try_from(d.len()).expect("length exceeds u8"));
            for x in d {
                a.extend(x.to_le_bytes())
            }
        } else {
            a.push(255)
        }
        emit("lower", text.as_bytes(), &a);
    }
}
fn numeric() {
    for v in [
        0.0f64,
        -0.,
        -10.,
        1e50,
        1e-99,
        f64::NAN,
        f64::INFINITY,
        1.0 / 3.0,
    ] {
        emit(
            "numeric",
            &v.to_le_bytes(),
            &length(Value::Num(v))
                .map(f32::to_bits)
                .unwrap_or(u32::MAX)
                .to_le_bytes(),
        );
    }
}
