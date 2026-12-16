include!("grid_reference.inc");
fn emit(mode: u32, s: &[u8], t: &[u8], r: &[u8], v: &[u32]) {
    let mut w = [0; 8];
    w[..v.len()].copy_from_slice(v);
    print!("grid ");
    for b in [mode, s.len() as u32, t.len() as u32, r.len() as u32]
        .into_iter()
        .chain(w)
        .flat_map(u32::to_le_bytes)
        .chain(s.iter().chain(t).chain(r).copied())
    {
        print!("{b:02x}")
    }
    println!()
}
fn place(s: &str) {
    let Some(p) = GridPlacement::parse(s) else {
        emit(0, s.as_bytes(), &[], &[], &[]);
        return;
    };
    let (a, x, f) = line(&p.start);
    let (b, y, l) = line(&p.end);
    emit(
        0,
        s.as_bytes(),
        p.css().as_bytes(),
        format!("{f}{l}").as_bytes(),
        &[
            1,
            a,
            x,
            b,
            y,
            f.len() as u32,
            l.len() as u32,
            p.is_valid() as u32,
        ],
    )
}
fn name(s: &str) {
    let (valid, escaped) = ks_ident(s);
    emit(1, s.as_bytes(), escaped.as_bytes(), &[], &[valid as u32]);
    for n in [
        GridLine::NamedLine(s.into(), 0),
        GridLine::NamedSpan(s.into(), 1),
    ] {
        typed(n)
    }
}
fn typed(a: GridLine) {
    let (kind, n, s) = line(&a);
    let p = GridPlacement::from_lines(a.clone(), GridLine::Auto);
    emit(
        2,
        s.as_bytes(),
        p.css().as_bytes(),
        &[],
        &[kind, n, a.is_valid() as u32],
    )
}
fn classify(kind: u32, s: &str) -> u32 {
    let t = s.to_ascii_lowercase();
    let tag = match (kind, t.as_str()) {
        (0, "auto") => 2,
        (0, "min-content") => 3,
        (0, "max-content") => 4,
        (0, "none") => 5,
        (0, "auto-fit") => 6,
        (0, "auto-fill") => 7,
        (0, _) => {
            if ks_ident(s).0 {
                1
            } else {
                8
            }
        }
        (1, "repeat") => 9,
        (1, "minmax") => 10,
        (1, "fit-content") => 11,
        (1, "calc" | "min" | "max" | "clamp") => 12,
        (2, "px") => 13,
        (2, "fr") => 14,
        (2, "rem") => 15,
        _ => 0,
    };
    emit(3, s.as_bytes(), &[], &[], &[kind, tag]);
    tag
}
fn tracks(s: &str) {
    let input = Input::read(s, &classify);
    let tokens = input
        .tokens
        .iter()
        .copied()
        .flat_map(u64::to_le_bytes)
        .collect::<Vec<_>>();
    for canonical in [false, true] {
        let bad = input.tokens.iter().enumerate().any(|(i, t)| {
            matches!(*t & 255, 12 | 15) && ks_math(&input.data[i], canonical).is_none()
        });
        let opt = if canonical {
            GridTracks::parse_wire(s)
        } else {
            GridTracks::parse(s)
        };
        let mut events = vec![];
        let mut css = String::new();
        if let Some(t) = &opt {
            css = t.css().into();
            for (e, _) in expected(t) {
                events.extend(e.to_le_bytes())
            }
        }
        emit(7, s.as_bytes(), &events, css.as_bytes(), &[
            opt.is_some() as u32, canonical as u32,
            opt.as_ref().map_or(0,|t| t.storage_len() as u32),
            opt.as_ref().is_some_and(|t|t.reads_rem()) as u32,
        ]);
        emit(
            4,
            &tokens,
            &events,
            css.as_bytes(),
            &[opt.is_some() as u32, bad as u32, ks_words(s)[2]],
        );
    }
}
fn main() {
    constructed();
    row_cases();
    for s in include_str!("grid_cases.inc").lines() {
        let s = if s == "<space>" { " " } else { s };
        place(s);
        tracks(s)
    }
    for s in [
        "1.23456789e-3px", "1e+2%", "+.5fr", "1.5%", "0e-9", "-0e2fr",
        "12.0px [x", "repeat(3, minmax(-0, 4px", "[-->] auto", "[]", "1px]",
        "1px [å λ]", "repeat(2, 1px]","1px [\\31 foo]", "1r\\65 m",
        "1rem /* comment */ 2rem", "minmax(1rem,calc((1% + 1px)))", "/**/1rem",
        "minmax(0, 1fr) [x] fit-content(22%)", "1px[initial]", "none/**/",
        "1\\70 x", "1fr 2rem", "1px 1e-5%", "2fr 1px [x][b]", "0px [x] []",
    ] { raw_only(s) }
    for s in [
        "",
        "/",
        "/*",
        "1/",
        "/1",
        "span",
        "-",
        "-foo",
        "-0",
        "--",
        "default",
        "inherit",
        "initial",
        "revert",
        "revert-layer",
        "unset",
        "span span",
        "span rail",
        "auto 1",
        "1 auto",
        "1 1",
        "1 a b",
        "1a",
        "span -1",
        "1 / 1 / 1",
        "span 1 rail / 2",
        "-10001",
        "-10000",
        "10000",
        "10001",
        "span 10000",
        "span 10001",
        "-32768",
        "65536",
        "-0",
        "0",
        "01",
        "+1",
        "10000.0",
        "1e2",
        "\0",
        "-\0",
        "x\0",
        "ab/ab",
        "ab / auto",
        "ab / cd",
        "span ab / ab",
        "auto / auto",
        "1/*x*/2",
        r"\31",
        r"-\31",
        r"\000041 bc",
        r"\000000",
        r"\D800",
        r"\10ffff",
        r"\110000",
        r"\a",
        r"\ ",
        r"\+x",
        "é\\😺",
        "--é",
        "a\\",
        "a\\\n",
        "\\41\r\nx",
        "/*a*/rail",
        "rail/*",
        "a\\ b / a\\ b",
        "\\61 uto",
        "\\73 pan 3",
        "span+2",
        "X / x",
        "span 3 x",
        "SPAN X 4",
        "span 2 / span 2",
    ] {
        place(s);
        name(s)
    }
    for i in 0..128u8 {
        name(&String::from_utf8(vec![i]).unwrap());
        place(&format!("{}rail", i as char))
    }
    for n in [i16::MIN, -10001, -10000, -1, 0, 1, 10000, 10001, i16::MAX] {
        typed(GridLine::Line(n));
        typed(GridLine::NamedLine("rail".into(), n))
    }
    for n in [0, 1, 10000, 10001, u16::MAX] {
        typed(GridLine::Span(n));
        typed(GridLine::NamedSpan("rail".into(), n))
    }
    for s in [
        "",
        "row",
        "column",
        "dense",
        "ROW dense",
        "dense row",
        "dense column",
        "column dense",
        "none",
        "NoNe",
        "first baseline",
        "first",
        "baseline",
        "safe",
        "unsafe",
        "safe  display",
        "safe/**/center",
        "row row",
        "dense dense",
        "row dense x",
        "row/column",
        "normal",
        "left",
        "right",
        "start",
        "end",
        "STRETCH",
        "center",
        "self-start",
        "self-end",
        "flex-start",
        "flex-end",
        "safe center",
        "safe left",
        "unsafe right",
        "unsafe left",
        "safe end",
        "unsafe self-start",
        "unsafe self-end",
        "safe flex-start",
        "safe flex-end",
        "unsafe center",
        "\\72 ow",
        "\\63 olumn",
        "\\6e one",
        "safe\\ start",
        "normal()",
    ] {
        emit(5, s.as_bytes(), &[], &[], &ks_words(s));
    }
    for v in [
        -0.,
        0.,
        1.,
        -12.5,
        1.234567,
        1e12,
        f32::MIN_POSITIVE,
        f32::MAX,
    ] {
        for (t, s) in [(T::Fr(v), "fr"), (T::Percent(v), "%"), (T::Points(v), "px")] {
            let x = GridTracks::from_tracks(vec![t]);
            emit(6, s.as_bytes(), x.css().as_bytes(), &[], &[v.to_bits()])
        }
    }
}

fn raw_only(s:&str) {
    for canonical in [false,true] {
        let opt=if canonical {GridTracks::parse_wire(s)} else {GridTracks::parse(s)};
        let mut events=vec![];
        if let Some(t)=&opt { for (e,_) in expected(t) {events.extend(e.to_le_bytes())} }
        emit(7,s.as_bytes(),&events,opt.as_ref().map_or("",|t|t.css()).as_bytes(),&[
            opt.is_some() as u32,canonical as u32,
            opt.as_ref().map_or(0,|t| t.storage_len() as u32),
            opt.as_ref().is_some_and(|t|t.reads_rem()) as u32,
        ]);
    }
}
include!("grid_construct.inc");
