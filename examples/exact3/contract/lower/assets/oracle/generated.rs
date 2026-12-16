// Each grammar has a separate repeatable stream. Assert messages give the
// exact input. Non-UTF8 is legal at the byte boundaries only.
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as usize
    }
    fn pick<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.next() % values.len()]
    }
    fn perturb(&mut self, b: &mut Vec<u8>, i: usize) {
        let j = self.next() % b.len();
        match self.next() % 8 {
            0 => b.truncate(j),
            1 => b[j..].fill(i as u8),
            2 | 3 => b[j] = i as u8,
            4 => b.insert(j, i as u8),
            _ => (),
        }
    }
}
// Keep the original binary stream intact. Exercise the directory
// independently so even an unperturbed fvar is often a later record.
fn directory(r: &mut Stream, i: usize) {
    let mut b = axis_inputs::sample();
    let before = if i == 0 { 1 } else { r.next() % 7 };
    let after = if i == 0 { 0 } else { r.next() % 4 };
    let size = 28 + (before + after) * 16;
    let mut rows = vec![0; size - 12];
    for (j, row) in rows.chunks_exact_mut(16).enumerate() {
        if j == before {
            row.copy_from_slice(&b[12..28]);
            row[8..12].copy_from_slice(&(size as u32).to_be_bytes());
        } else {
            let tag = if i == 0 {
                b"head"
            } else {
                r.pick(&[b"name", b"glyf", b"head", b"FVAR", b"fvar"])
            };
            row[..4].copy_from_slice(tag);
            if i != 0 && r.next() % 2 == 0 {
                row[8..16].copy_from_slice(&u64::MAX.to_be_bytes());
            }
        }
    }
    b[5] = (before + after + 1) as u8;
    b.splice(12..28, rows);
    if i != 0 {
        if i % 3 == 0 {
            let j = r.pick(&[
                5,
                23 + before * 16,
                27 + before * 16,
                size + 5,
                size + 9,
                size + 11,
            ]);
            b[j] = (i >> 1) as u8;
        }
        r.perturb(&mut b, i);
    }
    let bits = |a: font_axes::Axes| [a.wght, a.wdth].map(|v| v.map(|p| p.map(f32::to_bits)));
    assert_eq!(
        bits(font_axes::read(&b)),
        bits(k_axes::read(&b)),
        "directory {i} {b:?}"
    );
}

fn binary(r: &mut Stream, i: usize) {
    let mut text = format!("prefix{i}").into_bytes();
    text.push(i as u8);
    text.extend(r.next().to_le_bytes().into_iter().take(i % 7));
    let mut buf = [0u8; 64];
    let len = cl_assets_utf8(&text, 0, &mut buf).unwrap() as usize;
    let expected = std::str::from_utf8(&text)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert_eq!(expected.as_bytes(), &buf[..len], "UTF-8 {i} {text:?}");
    let mut b = axis_inputs::sample();
    for j in [48, 56, 68, 76] {
        b[j..j + 4].copy_from_slice(&(r.next() as u32).to_be_bytes());
    }
    if i % 3 == 0 {
        let j = r.pick(&[5, 23, 27, 33, 37, 39]);
        b[j] = i as u8;
    }
    r.perturb(&mut b, i);
    let bits = |a: font_axes::Axes| [a.wght, a.wdth].map(|v| v.map(|p| p.map(f32::to_bits)));
    assert_eq!(
        bits(font_axes::read(&b)),
        bits(k_axes::read(&b)),
        "axes {i} {b:?}"
    );
    let mut b = b"RIFF\0\0\0\0WAVE".to_vec();
    for _ in 0..r.next() % 4 {
        b.extend(r.pick(&[b"LIST", b"fact", b"bext", b"data", b"fmt "]));
        let len = r.next() % 17;
        b.extend((len as u32).to_le_bytes());
        b.extend((0..len + (len & 1)).map(|_| r.next() as u8));
    }
    let extra = r.next() % 4 == 0;
    let code = r.pick(&[1u16, 1, 3, 7, 65534]);
    let any = r.next() as u32;
    let rate = r.pick(&[7999u32, 8000, 8001, 96000, 96001, 44100, any]);
    let channels = r.pick(&[0u16, 1, 1, 2, 3]);
    let bits = r.pick(&[8u16, 16, 16, 24, 32]);
    b.extend(b"fmt ");
    b.extend((if extra { 40u32 } else { 16 }).to_le_bytes());
    b.extend(if extra { 65534u16 } else { code }.to_le_bytes());
    b.extend(channels.to_le_bytes());
    b.extend(rate.to_le_bytes());
    b.extend((i as u32).to_le_bytes());
    b.extend((channels * (bits / 8)).to_le_bytes());
    b.extend(bits.to_le_bytes());
    if extra {
        b.extend([0; 8]);
        b.extend(code.to_le_bytes());
        b.extend([0; 14]);
    }
    b.extend(b"data");
    b.extend(r.pick(&[0u32, 1, 4, 8, u32::MAX]).to_le_bytes());
    b.extend(r.next().to_le_bytes());
    r.perturb(&mut b, i);
    if i % 4096 == 0 && b.len() >= 12 {
        let length = 65500 + (i / 4096) % 96;
        let mut pad = b"JUNK".to_vec();
        pad.extend((length as u32).to_le_bytes());
        pad.resize(8 + length + (length & 1), 0);
        b.splice(12..12, pad);
        assert_eq!(sounds::parse(&b), k_wav::parse(&b), "paged WAV {i}");
        b.drain(12..20 + length + (length & 1));
    }
    assert_eq!(sounds::parse(&b), k_wav::parse(&b), "wav {i} {b:?}");
    let mut bytes = r
        .pick(&[
            &b"RIFF1234WEBP"[..],
            b"GIF89a",
            b"GIF87a",
            b"\x89PNG\r\n\x1a\n",
            b"BM",
            b"II*\0",
            b"MM\0*",
            b"\0\0\x01\0",
            b"\xff\xd8\xff",
            b"1234ftypheix",
            b"1234ftypavif",
            b"<svg/>",
        ])
        .to_vec();
    bytes.extend(i.to_le_bytes());
    r.perturb(&mut bytes, i);
    assert_eq!(
        bundled::sniff(&bytes),
        cl_bundled_raster(&bytes).unwrap(),
        "raster {i} {bytes:?}"
    );
}
fn paths(r: &mut Stream, i: usize) {
    let mut s = r
        .pick(&[
            "././", "/", "assets/", "deck/", "Assets/", "http:", "a+.:", "a:", "A\\", "",
        ])
        .to_owned();
    for _ in 0..r.next() % 6 {
        s.push_str(r.pick(&[
            "a", "../", "./", "..", ".", "/", "//", "?", "\\", ":", "é", "💫", "\0", "%", "-",
            "\r\n",
        ]));
    }
    if i % 3 != 0 {
        s.push_str(&format!("{i:x}"));
    }
    s.push_str(r.pick(&[".svg", ".SvG", ".png", ".", "", "/", "\\", " "]));
    let b = s.as_bytes();
    let (outside, path, error) = bundled::expected(&s);
    let mut msg = [0; 1024];
    let len = cl_bundled_refusal(b"image source", b, &mut msg).unwrap() as usize;
    assert_eq!(
        error.as_deref().unwrap_or("").as_bytes(),
        &msg[..len],
        "refusal {i} {s:?}"
    );
    assert_eq!(
        outside,
        cl_bundled_outside(b).unwrap() != 0,
        "outside {i} {s:?}"
    );
    assert_eq!(
        path.map(|x| (s.len() - x.len()) as u32).unwrap_or(u32::MAX),
        cl_bundled_svg_path(b).unwrap(),
        "svg_path {i} {s:?}"
    );
    assert_eq!(
        exact_plan::is_portable_asset_path(&s),
        plan_is_portable_asset_path(b).unwrap(),
        "portable {i} {s:?}"
    );
}
fn family(r: &mut Stream, i: usize) {
    let mut s = String::new();
    let n = if i % 512 == 0 {
        63 + r.next() % 4
    } else {
        1 + r.next() % 5
    };
    for j in 0..n {
        if j != 0 {
            s.push(',');
        }
        if j == 0 && i % 3 == 0 {
            s.push_str(&format!("f{i}"));
        }
        s.push_str(r.pick(&["", " ", "\u{a0}", "\n", "\t"]));
        s.push_str(r.pick(&[
            "unset",
            "inHErit",
            "revert-layer",
            "initial",
            "-apple-system",
            "'serif'",
            "\"a,b\"",
            "\"",
            "'",
            "ui-serif",
            "cursive",
            "a b",
            "a;",
            "1",
            "\\",
            "😀",
            "\0",
            "",
            "a-b",
            "font{",
            "\"monospace\"",
            "sans-serif",
        ]));
    }
    let stock = if family_clear(&s) || s.trim().is_empty() {
        Ok(vec![])
    } else {
        exact_forma::family_names(&s).map_err(|e| (e.id, e.message))
    };
    let actual = k_families::members(&s, Span::default(), false).map_err(|e| (e.id, e.message));
    assert_eq!(stock, actual, "family {i} {s:?}");
}
fn manifest(r: &mut Stream, i: usize) {
    let key = r.pick(&[
        "",
        "a",
        "web",
        "x\\ny",
        "\\u0061",
        "\\ud83d\\ude00",
        "é",
        "\\\"",
        "x\\u0000y",
    ]);
    let v = r.pick(&[
        "[]",
        "null",
        "true",
        "1",
        "-0.01e12",
        "{}",
        "[{},[]]",
        "\"\\\"[\"",
    ]);
    let section = r.pick(&["host", "deploy", "Host", "extra", "\\u0068ost"]);
    let sub = r.pick(&["store", "binaries", "host"]);
    let mut b = format!(
        r#"{{"host":{{"x{i}":{v},"{key}":{{}}}},"{section}":{{"{sub}":{{"{key}":{v}}}}}}}"#
    )
    .into_bytes();
    // Compare every admitted object before perturbing its disk spelling.
    let value: serde_json::Value = serde_json::from_slice(&b).unwrap();
    let check = |bytes: &[u8], admitted: bool, app: Option<&serde_json::Value>| {
        let mut data = [0; 1024];
        let mut rows = [0; 128];
        let n = if admitted {
            cl_icons_targets(bytes, true, 0, &mut data, &mut rows)
        } else {
            cl_icons_shipped_targets(bytes, 0, &mut data, &mut rows)
        }
        .unwrap();
        if let Some(app) = app {
            let want = icons::targets(None, Some(app));
            assert_eq!(
                n as usize,
                want.len(),
                "target count {i} {admitted} {bytes:?}"
            );
            for (t, row) in want.iter().zip(rows.chunks_exact(3)) {
                let name = &data[row[0] as usize..row[1] as usize];
                assert_eq!(t.name.as_bytes(), name, "target {i} {app:?}");
                let mut from = vec![];
                for bit in [1, 2, 4, 8] {
                    if row[2] & bit == 0 {
                        continue;
                    }
                    let mut buf = [0; 256];
                    let size = cl_assets_origin(name, bit, &mut buf).unwrap();
                    from.push(String::from_utf8(buf[..size as usize].to_vec()).unwrap());
                }
                assert_eq!(t.from, from, "origins {i} {app:?}");
            }
        } else {
            assert_eq!(n, u32::MAX - 1, "disk refusal {i} {bytes:?}");
        }
    };
    check(&k_targets::admitted_keys(&value), true, Some(&value));
    r.perturb(&mut b, i);
    check(&b, false, serde_json::from_slice(&b).ok().as_ref());
}
fn vector(r: &mut Stream, i: usize) {
    let view = r.pick(&[
        "viewBox='0 0 24 24'",
        "width='1px' height='3px'",
        "viewBox='-1,0,1,2'",
        "viewBox='0 0 1e-4 7'",
        "viewBox='0 0 .2 1'",
        "viewBox=''",
    ]);
    let tag = r.pick(&["g", "g", "defs", "mask", "svg", "g", "g", "clipPath"]);
    let intro = r.pick(&[
        "",
        "<title>title</title>",
        "<desc/>",
        "<metadata/>",
        "<style>.a{fill:red}</style>",
        "<!--x-->",
        "\n",
    ]);
    let paint = r.pick(&[
        "none",
        "currentColor",
        "red",
        "#abc",
        "#000000",
        "url(#id)",
        "rgba(0,0,0,1)",
        "transparent",
        "inherit",
        "",
    ]);
    let prop = r.pick(&[
        "",
        "stroke='blue'",
        "transform='scale(2)'",
        "fill-rule='evenodd'",
        "opacity='.5'",
        "style='fill: red; fill-rule:nonzero'",
        "style='stroke:none!important'",
        "class='a'",
    ]);
    let extra = r.pick(&[
        "",
        "<path d='M1'/>",
        "<rect/>",
        "<path fill='red' d='M2'/>",
        "",
    ]);
    let depth = if i % 2048 == 0 {
        127 + r.next() % 3
    } else {
        r.next() % 4
    };
    let mut s = format!(
        "<svg {view}>{intro}{}<{tag} fill='{paint}'><path {prop} d='M0 {i} Z'/>{extra}</{tag}>{}</svg>",
        "<g>".repeat(depth),
        "</g>".repeat(depth)
    );
    if i % 8 == 0 {
        s.truncate(r.next() % s.len());
    }
    if i % 11 == 0 {
        s.insert(r.next() % (s.len() + 1), char::from((i % 128) as u8));
    }
    assert_eq!(icon_svg::read(&s), k_svg::read(&s), "icon_svg {i} {s:?}");
}
fn syntax(r: &mut Stream, i: usize) {
    let key = format!("x{i}");
    let name = r.pick(&[
        "loading",
        "decoding",
        "fetchpriority",
        "-exact-safe-area-extend",
        "class",
        "",
        &key,
    ]);
    let tag = r.pick(&["image", "text", "column", "", &key]);
    let span = Span::default();
    let p = images::hint(r.pick(&["loading", "decoding", "fetchpriority"])).unwrap();
    let (allowed, _) = p.image_hint().unwrap();
    let atom = |s: &str| Box::new(Expr::Str(s.into(), span));
    let mut e = *atom(r.pick(&[allowed[0], &key, "", "lazy"]));
    for _ in 0..r.next() % 6 {
        let mut a = Box::new(e);
        let mut b = atom(r.pick(&[allowed[0], &key, "auto"]));
        if r.next() % 2 == 0 {
            std::mem::swap(&mut a, &mut b);
        }
        e = if r.next() % 2 == 0 {
            Expr::Ternary(atom("x"), a, b, span)
        } else {
            Expr::Match {
                subject: atom("x"),
                var: key.clone(),
                some: a,
                none: b,
                span,
            }
        };
    }
    assert_eq!(
        images::hint(name),
        k_images::hint(name),
        "hint {i} {name:?}"
    );
    let diagnostic = |e: Result<(), LowerError>| e.err().map(|x| (x.id, x.span, x.message));
    assert_eq!(
        diagnostic(images::check_value(p, allowed, &e, span)),
        diagnostic(k_images::check_value(p, allowed, &e, span)),
        "value {i} {e:?}"
    );
    let attrs = [name, &key, tag].map(|n| Attr {
        name: n.into(),
        value: Expr::None(span),
        span,
        written: true,
    });
    assert_eq!(
        diagnostic(images::check_tag(tag, &attrs)),
        diagnostic(k_images::check_tag(tag, &attrs)),
        "tag {i} {tag:?} {attrs:?}"
    );
    if i % 10000 == 0 {
        let long = "🤝".repeat(48);
        let mut attrs = vec![
            Attr {
                name: long.clone(),
                value: Expr::None(span),
                span,
                written: true,
            };
            256
        ];
        attrs[255].name = "loading".into();
        for tag in ["image", &long] {
            assert_eq!(
                diagnostic(images::check_tag(tag, &attrs)),
                diagnostic(k_images::check_tag(tag, &attrs))
            );
        }
        for tail in [allowed[0], &long] {
            let mut many = atom(tail);
            for _ in 0..130 {
                many = Box::new(Expr::Ternary(atom("x"), atom(allowed[0]), many, span));
            }
            assert_eq!(
                diagnostic(images::check_value(p, allowed, &many, span)),
                diagnostic(k_images::check_value(p, allowed, &many, span))
            );
        }
    }
    let mut file = File::default();
    let attrs = (0..r.next() % 6)
        .map(|j| {
            let mut span = span;
            span.line = j as u32 + 1;
            let x = r.pick(&[
                "perceptual",
                "saturation",
                "relative-colorimetric",
                "absolute-colorimetric",
                "",
                &key,
            ]);
            Attr {
                name: r.pick(&["src", "rendering-intent", &key]).into(),
                value: if r.next() % 4 == 0 {
                    Expr::None(span)
                } else {
                    Expr::Str(x.into(), span)
                },
                span,
                written: true,
            }
        })
        .collect();
    file.color_profiles.push(contract_syntax::ColorProfileDecl {
        name: format!("--p{i}"),
        attrs,
        span,
    });
    if i % 10000 == 0 {
        // Carry a selected source through a full page, replace it and
        // publish errors at either end. Include NULs in both insertions.
        let profile = &mut file.color_profiles[0];
        let copies = if i % 20000 == 0 { 12000 } else { 60 };
        profile.name = format!("--p\0{}", "猫".repeat(copies));
        for j in 0..259 {
            let (name, value) = match j {
                0 | 258 => ("extra\0descriptor", "invalid"),
                1 | 256 => ("src", profile.name.as_str()),
                129 => ("rendering-intent", "absolute-colorimetric🚲🚲🚲"),
                _ => ("rendering-intent", "perceptual"),
            };
            profile.attrs.push(Attr {
                name: name.into(),
                value: Expr::Str(value.into(), span),
                span,
                written: true,
            });
        }
    }
    let (mut a, mut b) = (Lowerer::default(), Lowerer::default());
    let _ = a.declare_color_profiles(&file);
    let _ = b.adapted_profiles(&file);
    assert_eq!(a.b.0, b.b.0, "profile {i} {:?}", file.color_profiles);
    let errors = |l: Lowerer| {
        l.errors
            .into_iter()
            .map(|x| (x.id, x.span, x.message))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        errors(a),
        errors(b),
        "profile {i} {:?}",
        file.color_profiles
    );
}
fn spellings(r: &mut Stream, i: usize) {
    use exact_kernel_style::generated::{SYMBOL_ROLES, symbol_role};
    static ALIASES: std::sync::OnceLock<Vec<&str>> = std::sync::OnceLock::new();
    let aliases = ALIASES.get_or_init(|| include_str!("roles.txt").lines().collect());
    let key = r.pick(aliases);
    let mut name = key.replace('-', r.pick(&[".", "_", "-", "/"]));
    match i % 8 {
        0 => name.make_ascii_uppercase(),
        1 => name.push_str(&"x".repeat(63 + (r.next() % 3) - name.len())),
        2 => name.push_str(&format!("\0{i}")),
        3 => name.insert(r.next() % (name.len() + 1), 'é'),
        4 => name.push_str(&i.to_string()),
        _ => (),
    }
    let got = cl_assets_symbol_role(name.as_bytes()).unwrap();
    assert_eq!(
        symbol_role(&name),
        SYMBOL_ROLES.get(got as usize).copied(),
        "role {i} {name:?}"
    );
    let target = r.pick(&["android", "linux", "watchos", "web", "", &name]);
    let mut buf = [0u8; 512];
    let n = cl_icons_without(target.as_bytes(), &mut buf).unwrap() as usize;
    assert_eq!(
        icons::without(target).unwrap_or_default().as_bytes(),
        &buf[..n],
        "without {i} {target:?}"
    );
    let item = icons::Resolved {
        name: String::new(),
        sf: name,
        view_box: format!("0 0 {i} 32"),
        path: r.pick(&["", "evenodd:M1", "M2;M3"]).into(),
        svg: r.pick(&["", "p.svg", "é|x"]).into(),
    };
    let n = cl_icons_form(
        item.sf.as_bytes(),
        item.view_box.as_bytes(),
        item.path.as_bytes(),
        item.svg.as_bytes(),
        &mut buf,
    )
    .unwrap() as usize;
    assert_eq!(item.form().as_bytes(), &buf[..n], "form {i} {item:?}");
}
fn main() {
    let mut count = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(
            ch.is_whitespace(),
            base_whitespace(ch as u32).unwrap(),
            "{ch:?}"
        );
        assert_eq!(
            ch.is_alphanumeric(),
            base_alphanumeric(ch as u32).unwrap(),
            "{ch:?}"
        );
        count += 1;
    }
    println!("unicode {count}");
    let groups: [(&str, fn(&mut Stream, usize)); 8] = [
        ("utf8,axes,wav,raster", binary),
        ("paths", paths),
        ("family", family),
        ("admitted,disk", manifest),
        ("icon_svg", vector),
        ("hint,tag,value,profile", syntax),
        ("role,without,form", spellings),
        ("directory", directory),
    ];
    for (id, (names, run)) in groups.into_iter().enumerate() {
        let mut r = Stream(0xa1da_40b7_9c55_b7e1 ^ id as u64);
        let mut n = 0;
        for i in 0..1_000_000 {
            run(&mut r, i);
            n += 1;
        }
        for name in names.split(',') {
            println!("{name} {n}");
        }
    }
}
