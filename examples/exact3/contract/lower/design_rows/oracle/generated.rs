// Compiled inside a fresh copy of the Rust rows module, with the original
// controls, inheritance, row logic and tags. K gets only projections.
use super::super::inherit;
use super::*;
use crate::{control_roles as roles, dr_ffi as k, dr_view::View, icons::Target};
use contract_syntax::Node;

fn count(n: usize) -> u32 {
    n.try_into().unwrap()
}

// Build two named styles and an admitted folding independently of the
// overlay. Compare their current class, ordered attributes, transitive
// names, bases, quiet defaults and inherited flags to the original code.
fn generation(
    i: u32,
    seed: u32,
    token: &str,
    text: &str,
    file: &mut contract_syntax::File,
    folded: &mut forma::Folding,
    declared: &Arc<Declared>,
    cx: &mut Quiet,
) {
    let span = Span::at(seed, 2, 7, 0);
    let attr = |name: &str, value| Attr {
        name: name.into(),
        value,
        span,
        written: true,
    };
    let late = if i % 3 == 0 { token } else { text };
    file.styles[0].name = token.into();
    file.styles[1].name = late.into();
    let key = match i % 4 {
        0 => token,
        1 => late,
        2 => "absent",
        _ => "",
    };
    let attrs = [attr("class", Expr::Ident(key.into(), span))];
    let actual = Fonts::of(file, &attrs, false, declared);
    let names = format!("{token}{late}");
    let mut dst = [u32::MAX; 2];
    let n = k::cl_rows_class(
        names.as_bytes(),
        &[count(token.len()), 0, 1, count(names.len()), 1, 2],
        &[0, 1],
        key.as_bytes(),
        u32::MAX,
        &[0, 1],
        &[],
        &mut [0; 9],
        &mut vec![0; names.len() + 8],
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    assert_eq!(n != 0, actual.is_some());
    if let Some(fonts) = actual {
        assert_eq!(n, 2);
        assert_eq!(fonts.attrs, file.styles[dst[0] as usize].attrs);
    }
    let entry = ThemeEntry {
        inherited: seed & 2 != 0,
        name: token.into(),
        role: None,
        value: text.into(),
        slices: vec![token.into(), "alt".into()][..(i % 3) as usize].to_vec(),
        kind: forma::Kind::Length,
        span,
    };
    let mut values = [u32::MAX];
    let mut flags = [255];
    let count_slices = count(entry.slices.len());
    let tuple_ids = [0, 2];
    let pool = [token, text, "alt"];
    let mode = if i % 4 == 0 { u32::MAX } else { i % 3 };
    let stack = cx.stacks(std::slice::from_ref(&entry));
    let input = [
        u32::from(entry.inherited),
        0,
        u32::MAX,
        1,
        entry.kind as u32,
        0,
        count_slices,
    ];
    for m in [mode, u32::MAX] {
        assert_eq!(
            k::cl_rows_theme(
                u64::from(seed),
                &input,
                &tuple_ids[..entry.slices.len()],
                m,
                &mut flags,
                &mut values
            )
            .unwrap(),
            1
        );
        assert_eq!(flags[0], u8::from(entry.inherited));
        assert_eq!(
            pool[values[0] as usize],
            entry.slices.get(m as usize).unwrap_or(&stack[0])
        );
    }

    let owner = &mut folded.tokens[0];
    owner.name = text.into();
    owner.names = vec![token.into()];
    owner.bases = vec!["base".into()];
    let root = match i % 4 {
        0 => token,
        1 => "base",
        2 => "unrelated",
        _ => text,
    };
    let left = Left {
        words: [text.to_owned()].into_iter().collect(),
        ..Default::default()
    };
    let mut buf = String::new();
    let ends = [root, text, token, "base", text].map(|s| {
        buf.push_str(s);
        count(buf.len())
    });
    assert_eq!(
        k::cl_rows_folded(
            u64::from(seed),
            buf.as_bytes(),
            &ends,
            1,
            &[3, 4],
            false,
            &[],
            &[8, 0, 5],
            &mut [0; 4],
            &mut [0; 4],
            &mut [0; 4],
            &mut [],
            &mut [0]
        )
        .unwrap(),
        u32::from(left.reaches(&[root], folded))
    );
}

// Feed provider answers independently in the order required by Rust's
// judge, including failed ancestor reads and first-component errors.
fn dialogue(seed: u32, name: &str, target: u32, ids: &[u8], expanded: bool, inherited: bool) {
    let own = seed & 2 != 0;
    let computed = seed & 8 != 0;
    let numeric = seed & 256 != 0;
    let within = &[0, 1, 2][..(seed as usize >> 10) % 4];
    let mut expected = Vec::new();
    if !inherited {
        for &id in within {
            expected.push((8, id));
        }
        if own {
            expected.push((9, count(within.len())));
        }
        if own && matches!(name, "font" | "font-family") {
            expected.push((if name == "font" { 2 } else { 3 }, 0));
        } else if computed {
            expected.push((5, 0));
        } else if expanded {
            for &id in ids {
                expected.push((4, u32::from(id)));
            }
        } else {
            expected.push((10, 0));
            expected.push((if numeric { 6 } else { 7 }, 0));
        }
    }
    let mut cursor = [0; 12];
    let mut verdict = [u32::MAX];
    let mut passed = [0];
    let mut reply = vec![];
    let mut want = u32::MAX - 1;
    let mut received = false;
    let fail = (seed >> 16) as usize % (expected.len() + 1);
    let mut step = |reply: &[u64], cursor: &mut [u64]| {
        k::cl_rows_ask(
            1,
            3,
            0,
            target,
            inherited,
            own,
            computed,
            name.as_bytes(),
            within,
            ids,
            reply,
            cursor,
            &mut verdict,
            &mut passed,
        )
        .unwrap()
    };
    for (i, (op, id)) in expected.into_iter().enumerate() {
        assert_eq!(step(&reply, &mut cursor), op);
        assert_eq!(cursor[3], i as u64);
        assert_eq!(cursor[9], u64::from(id));
        if op == 3 {
            received = false;
        }
        assert_eq!(cursor[5], if received { 21 } else { u64::from(u32::MAX) });
        let value = match op {
            9 => 21,
            10 => u64::from(numeric),
            _ => u64::from(seed & 1),
        };
        let failed = i == fail && op != 10;
        reply = vec![
            u64::from(op),
            i as u64,
            value,
            if failed { 9 } else { u64::from(u32::MAX) },
            17,
        ];
        if failed {
            want = if matches!(op, 8 | 9) {
                u32::MAX - 2
            } else {
                17
            };
            break;
        }
        if matches!(op, 2 | 3) && value == 0 {
            want = u32::MAX - 2;
        }
        if op == 9 {
            received = true;
        }
    }
    assert_eq!(step(&reply, &mut cursor), 11);
    assert_eq!(verdict, [want]);
    assert_eq!(passed, [u8::from(want == u32::MAX - 1)]);
    assert_eq!(cursor[11], if want == 17 { 9 } else { u64::from(u32::MAX) });
}

fn sample(
    i: u32,
    seed: u32,
    file: &mut contract_syntax::File,
    cx: &mut LowerCx,
    declared: &Arc<Declared>,
    styles: &mut contract_syntax::File,
    folded: &mut forma::Folding,
    quiet: &mut Quiet,
) {
    use forma::Kind::*;
    let kind = [
        Color, Length, Number, BoxShadow, TextShadow, Duration, Easing, Type, Family,
    ][(i % 9) as usize];
    let span = Span::at(seed, 1, 7, 0);
    let select = |s: &[&'static str], shift: u32| s[((seed >> shift) as usize) % s.len()];
    let sep = select(
        &[
            "", " ", "\r\n", "\t", "\u{a0}", "\u{2003}", "\0", "\u{1f}", "é", "()", ".", "-", "_",
            "💡",
        ],
        9,
    );
    let token = select(&["A", "B", "a.b", "x-3", "", "A_B", "é", "0"], 1);
    let text = if i % 65536 == 0 {
        "A".repeat(65535)
    } else {
        format!(
            "{token}{sep}{}{}",
            seed % 1009,
            select(&["A", " B", "", "\nA", "_a"], 14)
        )
    };
    generation(i, seed, token, &text, styles, folded, declared, quiet);
    let read = if seed & 1 == 0 { token } else { text.as_str() };
    let name = select(
        &[
            "padding",
            "border",
            "flex",
            "color",
            "font-weight",
            "font",
            "font-style",
            "font-family",
            "animation",
            "transition",
            "opacity",
            "text-shadow",
            "line-height",
            "font-size",
            "id",
            "",
        ],
        4,
    );
    let attr = |n: &str, v: Expr| Attr {
        name: n.into(),
        value: v,
        span,
        written: true,
    };
    let s = |t: &str| Expr::Str(t.into(), span);
    let a = attr(name, s(read));
    let ids: Vec<u8> = crate::tags::rows(&a).iter().map(|r| *r as u8).collect();
    let ds = [(text.clone(), kind), ("A".into(), Length)];
    let mut data = text.clone();
    data.push('A');
    let table = [
        0,
        count(text.len()),
        kind as u32,
        count(text.len()),
        1,
        Length as u32,
    ];
    let answer = inherit::unsaid(&ds, &a, &[]);
    let mut w = [0; 5];
    assert_eq!(
        k::cl_theme_inherit(data.as_bytes(), &table, true, read.as_bytes(), &ids, &mut w).unwrap(),
        u32::from(answer)
    );
    assert_eq!(
        k::cl_theme_inherit_kind(kind as u32, &ids).unwrap(),
        inherit::unsaid_kind(kind, &a)
    );
    let mode = i % 3;
    let descriptors = [count(data.len()), count(read.len()), 0, count(ids.len())];
    data.push_str(read);
    let mut kept_ids = [u32::MAX];
    let mut omitted = [u32::MAX];
    let status = k::cl_theme_inherit_partition(
        data.as_bytes(),
        &table,
        &descriptors,
        &ids,
        mode,
        &mut kept_ids,
        &mut omitted,
        &mut w,
    )
    .unwrap();
    assert_eq!(status, if mode == 0 && !answer { 3 } else { 0 });
    assert_eq!(kept_ids[0] == 0, mode != 0 && !answer);
    assert_eq!(omitted[0] == 0, mode == 2 && answer);
    let target = match crate::tags::attr_valued(name, &a.value) {
        Some(crate::tags::AttrTarget::Flex) => 4,
        Some(crate::tags::AttrTarget::Shorthand) => 5,
        _ => 0,
    };
    let n = name.as_bytes();
    let expansion = expanded(&a).is_some();
    assert_eq!(k::cl_rows_font_row(n).unwrap(), font_row(name));
    let fonts = Fonts::of(file, std::slice::from_ref(&a), false, declared).unwrap();
    assert_eq!(k::cl_rows_fonts_of(n).unwrap(), !fonts.attrs.is_empty());
    assert_eq!(k::cl_rows_expanded(n, target).unwrap(), expansion);
    assert_eq!(
        k::cl_rows_kept(n, target, &ids, &[2]).unwrap(),
        kept(&a).map_or(0, |b| 1 + u32::from(b))
    );
    let whole = expansion || matches!(name, "font" | "font-family");
    assert_eq!(k::cl_rows_whole(n, target, false).unwrap(), whole);
    let mut occurrence = [u32::MAX; 2];
    assert_eq!(
        k::cl_rows_occurrences(n, target, false, &[2], &mut occurrence).unwrap(),
        1
    );
    assert_eq!(occurrence, [0, if whole { 0 } else { 2 }]);
    dialogue(seed, name, target, &ids, expansion, answer);
    let op = if expansion { 4 } else { 7 };
    assert_eq!(
        k::cl_rows_judge(n, target, false, false, false, false, false).unwrap(),
        op
    );
    assert_eq!(
        k::cl_rows_service(n, target, 0, 0, false, false, false, false, 1).unwrap(),
        op
    );
    let bytes = format!("{token}{text}");
    let mut words = vec![0; text.len() + 1];
    let mut picked = [u32::MAX];
    let length = k::cl_rows_select(
        bytes.as_bytes(),
        &[count(token.len()), count(bytes.len())],
        1,
        0,
        false,
        &[],
        &[0, 0, 2],
        &mut [0],
        &mut [0],
        &mut words,
        &mut picked,
    )
    .unwrap();
    let hit = scan::words(&text).any(|w| w == token);
    assert_eq!(length, u32::from(hit));
    assert_eq!(picked[0] == 0, hit);
    let cond = |yes, no| {
        Expr::Ternary(
            Box::new(Expr::Bool(false, span)),
            Box::new(yes),
            Box::new(no),
            span,
        )
    };
    // Observe the original class provider's lookup count, including
    // shadowed duplicate names. A refused value must not publish an id.
    let ident = || Expr::Ident(token.into(), span);
    let (value, kind) = match i % 3 {
        0 => (ident(), 8),
        1 => (cond(ident(), ident()), 4),
        _ => (s(token), 2),
    };
    let mut keys = [attr("Class", s("ignored")), attr("class", value)];
    if seed & 4 != 0 {
        keys[0] = attr("class", ident());
    }
    if seed & 16 != 0 {
        keys[1].name = "Class".into();
    }
    let visits = std::cell::Cell::new(0);
    let result = crate::class::rows(
        &keys,
        &|_| {
            visits.set(visits.get() + 1);
            Some(&[])
        },
        &[],
    );
    let expected = match result {
        Ok(None) => 1,
        Err(_) => 2,
        Ok(Some(_)) => 2 + visits.get(),
    };
    let mut index = [u32::MAX];
    let choice = k::cl_rows_font_class(
        format!("{}{}", keys[0].name, keys[1].name).as_bytes(),
        &[5, 10],
        &[if seed & 4 != 0 { 8 } else { 2 }, kind],
        &mut index,
    )
    .unwrap();
    assert_eq!(choice, expected);
    if choice >= 3 {
        assert_eq!(index[0], u32::from(seed & 4 == 0));
    } else {
        assert_eq!(index[0], u32::MAX);
    }
    let v = &mut file.components[0].view;
    let Node::Element {
        tag,
        attrs,
        span: at,
        positional,
        ..
    } = &mut v[0]
    else {
        unreachable!()
    };
    *at = span;
    *tag = select(
        &[
            "input", "input", "button", "select", "progress", "textarea", "column",
        ],
        7,
    )
    .to_owned();
    attrs.clear();
    positional.clear();
    match i % 7 {
        1 => positional.push(Expr::Ident("switch".into(), span)),
        2 => positional.push(s("switch")),
        3 => positional.push(Expr::Ident("SWITCH".into(), span)),
        4 => positional.extend([s("x"), Expr::Ident("switch".into(), span)]),
        _ => {}
    }
    let class = format!("A{sep}B");
    let mut e = match i % 13 {
        0 => s("a"),
        1 => s("b"),
        2 => Expr::Bool(true, span),
        3 => Expr::None(span),
        4 => Expr::Ident("A".into(), span),
        _ => s(&class),
    };
    if i % 5 == 0 {
        e = cond(e, Expr::Ident(token.into(), span))
    }
    if i % 11 == 0 {
        e = cond(Expr::None(span), e)
    }
    attrs.push(attr("class", e));
    let key = match tag.as_str() {
        "button" => "buttonStyle",
        "input" => "type",
        "progress" => "start",
        _ => "appearance",
    };
    attrs.push(attr(
        key,
        s(select(
            &[
                "checkbox",
                "radio",
                "range",
                "text",
                "filled",
                "NONE",
                "search",
                "prominent-glass",
                "",
            ],
            10,
        )),
    ));
    if seed & 512 != 0 {
        attrs.push(attr("disabled", Expr::Bool(seed & 16 != 0, span)))
    }
    if seed & 8192 != 0 {
        attrs.push(attr(
            "accent-color",
            cond(
                s("auto"),
                if i % 3 == 0 {
                    Expr::None(span)
                } else {
                    s(token)
                },
            ),
        ))
    }
    // Keep most of the free combinations. Periodically force macOS
    // and vary just one condition, where a different control name or
    // role span is observable even if the warning count stays the same.
    let edge = i % 64;
    cx.roles.truncate(2);
    if edge < 16 {
        attrs.clear();
        *tag = "select".into();
        match edge {
            0 | 1 => attrs.push(attr(
                "appearance",
                cond(
                    s("none"),
                    if edge == 0 {
                        Expr::None(span)
                    } else {
                        s("NONE")
                    },
                ),
            )),
            2..=4 => {
                *tag = "progress".into();
                if edge != 3 {
                    attrs.push(attr("value", Expr::Bool(edge == 2, span)));
                }
                attrs.push(attr("start", s(token)));
            }
            5 => cx
                .roles
                .push(("AccentColor".into(), Span::at(seed, 9, 3, 0))),
            6 | 7 => attrs.push(attr(
                if edge == 6 {
                    "Accent-Color"
                } else {
                    "accent-color"
                },
                s("red"),
            )),
            8..=11 => attrs.push(attr(
                "class",
                s(["A\u{85}B", "A B", "A\u{200b}B", "A\u{a0}B"][(edge - 8) as usize]),
            )),
            12 | 13 => attrs.push(attr(if edge == 12 { "title" } else { "class" }, s("A"))),
            14 | 15 => attrs.push(attr(
                "accent-color",
                cond(
                    s("auto"),
                    if edge == 14 {
                        Expr::None(span)
                    } else {
                        s("red")
                    },
                ),
            )),
            _ => unreachable!(),
        }
    }
    let mut view = View::new(&file.styles);
    let [lo, hi] = view.attributes(attrs);
    let expected = roles::Rows::of(attrs, &file.styles);
    let mut all = [0; 32];
    let len = k::cl_control_roles_all(
        view.text.as_bytes(),
        &view.attrs,
        &view.expr,
        &view.classes,
        lo,
        hi,
        &mut all,
    )
    .unwrap();
    let mut seen = 0;
    for (j, a) in expected.all().enumerate() {
        assert!(std::ptr::eq(a, view.refs[all[j] as usize]));
        seen += 1;
    }
    assert_eq!(seen, len);
    cx.targets.clear();
    if edge < 16 {
        cx.targets.push(Target {
            name: "macos".into(),
            from: vec![],
        });
    } else if seed & 8 != 0 {
        cx.targets.push(Target {
            name: select(
                &[
                    "ios", "web", "macos", "android", "linux", "windows", "terminal",
                ],
                16,
            )
            .into(),
            from: vec![],
        })
    }
    let r = f64::from_bits((u64::from(seed) << 32) | u64::from(i));
    let dark = i % 2 == 1;
    roles::note_accent(cx, Some((r, dark)));
    let mut ink = [0; 3];
    assert!(k::cl_control_roles_note_accent(true, r.to_bits(), dark, &mut ink).unwrap());
    assert_eq!(
        ink,
        [1, cx.accent_ink.unwrap().0.to_bits(), u64::from(dark)]
    );
    let mut warnings = vec![];
    roles::unreachable(cx, v, &file.styles, &mut warnings);
    let mut view = View::new(&file.styles);
    view.pack(cx, v);
    compare_diagnostics(&view, &warnings, r, dark);
}

fn compare_diagnostics(view: &View, warnings: &[crate::LowerError], r: f64, dark: bool) {
    let mut out = [0; 48];
    let mut buf = [0; 4096];
    let len = k::cl_control_roles(
        view.text.as_bytes(),
        &view.attrs,
        &view.expr,
        &view.classes,
        &view.nodes,
        &view.targets,
        &view.roles,
        r,
        dark,
        &mut out,
        &mut buf,
    )
    .unwrap();
    assert_eq!(len, count(warnings.len()));
    let mut start = 0;
    for (j, w) in warnings.iter().enumerate() {
        let end = out[3 * j + 2] as usize;
        assert_eq!(
            w.id,
            match out[3 * j] {
                1 => "forma-contrast",
                2 => "forma-unreachable",
                _ => panic!(),
            }
        );
        assert_eq!(w.span, view.spans[out[3 * j + 1] as usize]);
        assert_eq!(w.message, std::str::from_utf8(&buf[start..end]).unwrap());
        start = end;
    }
}

// Rust string arguments are already valid UTF-8. Exercise the wire
// validation that precedes the typed operations against std::str too.
fn wire(seed: u32, ordinal: u32) -> bool {
    let bytes = seed.to_le_bytes();
    let raw = &bytes[..(ordinal % 5) as usize];
    let valid = std::str::from_utf8(raw).is_ok();
    let end = count(raw.len());
    let mut payload = vec![b'x'];
    payload.extend_from_slice(raw);
    let mut dst = [0; 5];
    let mut detail = [0; 9];
    let mut origin = [u32::MAX];
    let receipt = k::cl_rows_messages(
        &[0, 0],
        &[0; 7],
        &[seed, 1, 2, 3],
        &[0, 1, 1 + end],
        &payload,
        &mut origin,
        &mut detail,
        &mut dst,
    )
    .unwrap();
    assert_eq!(receipt, if valid { 1 } else { u32::MAX });
    if valid {
        assert_eq!(detail, [0, 1, 1, 1 + end, seed, 1, 2, 3, 0]);
        assert_eq!(&dst[..payload.len()], payload);
        assert_eq!(origin, [0]);
    }
    let v = seed % 9;
    let mut values = [0; 4];
    let key = seed % 5;
    let mut expected = vec![u32::from(key == 0)];
    if key == 0 {
        for x in [v, 0, v] {
            if !expected[1..].contains(&x) {
                expected.push(x);
            }
        }
    }
    let n = k::cl_rows_measure(&[0, 8, 3], &[v, 0, v], key, &mut values).unwrap();
    assert_eq!(&values[..n as usize], expected);
    let mut names = [0; 20];
    let mut slots = [0; 28];
    let mut book = [0; 3];
    let mut exact = [0; 2];
    let mut first = vec![b'F'];
    first.extend(raw);
    let mut second = first.clone();
    second.make_ascii_lowercase();
    let mut family = [first.as_slice(), second.as_slice()].concat();
    let size = count(family.len());
    family.resize(2 * family.len(), 0);
    let generation = u64::from(seed) + 1;
    assert_eq!(
        k::cl_rows_catalog(
            generation,
            &[count(first.len()), 2, size, 4],
            &[seed % 65536, seed % 2, 600, 0],
            &mut family,
            &mut names,
            &mut slots,
            &mut book,
            &mut exact
        )
        .unwrap(),
        3
    );
    let mut query = second.clone();
    if key != 1 {
        query[0] = b'G';
    }
    if seed & 1 == 0 {
        query.make_ascii_uppercase();
    }
    let expected = [first, second]
        .iter()
        .position(|v| v.eq_ignore_ascii_case(&query));
    family.extend(query);
    let declared = k::cl_rows_declared(
        generation,
        &book,
        &exact,
        &mut family,
        &mut names,
        &mut slots,
    )
    .unwrap();
    assert_eq!(declared, expected.map_or(1, |i| count(i) + 2));
    let lookup = k::cl_rows_class(
        b"",
        &[],
        &[],
        raw,
        u32::MAX,
        &[],
        &[],
        &mut [0; 3],
        &mut [],
        &mut [],
    )
    .unwrap();
    assert_eq!(lookup, if valid { 0 } else { u32::MAX });
    let folded = k::cl_rows_folded(
        u64::from(seed),
        raw,
        &[end],
        1,
        &[],
        false,
        &[],
        &[],
        &mut [0],
        &mut [],
        &mut [0],
        &mut [],
        &mut [],
    )
    .unwrap();
    assert_eq!(folded, if valid { 0 } else { u32::MAX });
    let tag = u32::from(bytes[0]);
    let status =
        k::cl_control_roles_all(raw, &[0, end, 0, 1, 0], &[tag, 0, end], &[], 0, 1, &mut [0])
            .unwrap();
    assert_eq!(
        status,
        if valid && tag <= 5 { 1 } else { u32::MAX - 1 },
        "attribute input {raw:?}, tag {tag}"
    );
    let status = k::cl_rows_select(
        raw,
        &[end],
        1,
        0,
        false,
        &[],
        &[],
        &mut [0],
        &mut [0],
        &mut [],
        &mut [],
    )
    .unwrap();
    assert_eq!(
        status,
        if valid { 0 } else { u32::MAX },
        "selection input {raw:?}"
    );
    let status = k::cl_theme_inherit(&[], &[], true, raw, &[], &mut [0; 3]).unwrap();
    assert_eq!(
        status,
        if valid { 0 } else { 5 },
        "inheritance input {raw:?}"
    );
    !valid
}

// Distinct source locations make a linear search for each span quadratic.
// Compare every output and first-use span at all three audit sizes. Record
// timings separately since elapsed time varies with host load.
fn packing() {
    use std::time::Instant;
    let file = contract_syntax::parse(
        "component App\n  view\n    select accent-color=\"red\" disabled=true\n",
    )
    .unwrap();
    let mut cx = LowerCx::default();
    for host in ["ios", "macos", "web", "linux", "windows", "android"] {
        cx.targets.push(Target {
            name: host.into(),
            from: vec![format!("`{host}/`")],
        });
    }
    cx.roles.push(("AccentColor".into(), Span::at(1, 1, 1, 0)));
    for n in [5000, 10000, 20000] {
        let mut nodes = vec![file.components[0].view[0].clone(); n];
        for (i, node) in nodes.iter_mut().enumerate() {
            let Node::Element { attrs, span, .. } = node else {
                unreachable!()
            };
            let line = count(i) + 4;
            *span = Span::at(line, 5, 11, 0);
            for (j, a) in attrs.iter_mut().enumerate() {
                let col = 12 + count(j) * 20;
                a.span = Span::at(line, col, col + 10, 0);
            }
        }
        let mut warnings = vec![];
        let t = Instant::now();
        roles::unreachable(&cx, &nodes, &[], &mut warnings);
        let rust = t.elapsed().as_micros();
        let t = Instant::now();
        let mut view = View::new(&[]);
        view.pack(&cx, &nodes);
        let pack = t.elapsed().as_micros();
        assert_eq!(view.spans.len(), 2 * n + 1);
        assert_eq!(warnings.len(), 1);
        assert!(!k::cl_control_roles_needs_styles(view.text.as_bytes(), &view.attrs).unwrap());
        let t = Instant::now();
        compare_diagnostics(&view, &warnings, 3.0, false);
        println!(
            "design_rows packing {n} rust_us {rust} pack_us {pack} k_us {}",
            t.elapsed().as_micros()
        );
    }
}

fn word(n: usize) -> u32 {
    count(n)
}

// Compare both the checked value and the ordered synthetic names that
// survive strict and loose errors. The two sides share only the Forma
// checker, which is an external callback for contract/lower.
fn preview_pairs() {
    let source = forma::parse("forma t\n\ntheme\n  gap = 2px\n").unwrap();
    let mut invalid = source.clone();
    invalid.tokens[0].value.value = "missing".into();
    let values = [
        "gap",
        "3px",
        "noSuchToken",
        "bogus(",
        "#123456",
        "0",
        "é",
        "gap",
    ];
    let mut admitted = 0;
    let mut refused = 0;
    let mut dropped = 0;
    for i in 0..2048usize {
        let design = if i % 19 == 0 { &invalid } else { &source };
        let mut strict = false;
        let inputs = (0..i % 6)
            .map(|j| {
                strict ^= (i >> (j + 1)) & 1 != 0;
                (values[(i >> (j * 2)) % values.len()].to_owned(), strict)
            })
            .collect::<Vec<_>>();
        let mut synth = inputs
            .iter()
            .map(|(expr, strict)| scan::Synthetic {
                expr: expr.clone(),
                strict: *strict,
                span: Span::default(),
            })
            .collect::<Vec<_>>();
        let expected = fold(design, &mut synth, &mut |_, _| {}).map(|f| {
            let names = synth.into_iter().map(|v| v.expr).collect::<Vec<_>>();
            dropped += inputs.len() - names.len();
            (f, names)
        });
        if expected.is_some() {
            admitted += 1;
        } else {
            refused += 1;
        }
        assert_eq!(
            check_preview(design, &inputs),
            expected,
            "preview input {i} {inputs:?}"
        );
    }
    assert!(admitted > 0 && refused > 0 && dropped > 0);
    println!("design_rows previews {admitted} admitted {refused} refused {dropped} dropped");
}

#[test]
fn text_inputs() {
    preview_pairs();
    packing();
    let mut file=contract_syntax::parse("style A\n  role=\"switch\"\nstyle B\n  appearance=\"none\"\ncomponent App\n  view\n    input\n").unwrap();
    let mut cx = LowerCx::default();
    cx.roles.push(("AccentColor".into(), Span::at(1, 1, 1, 0)));
    cx.roles.push(("Field".into(), Span::at(2, 1, 1, 0)));
    let declared = Arc::new(Declared::default());
    let mut styles=contract_syntax::parse("style A\n  font-family=\"Old\"\nstyle B\n  font-family=\"New\"\ncomponent App\n  view\n    input\n").unwrap();
    let mut folded =
        forma::check("forma t\n\ntheme\n  gap = 2px\n", &super::super::vocab()).unwrap();
    let mut quiet = Quiet {
        cx: LowerCx::default(),
    };
    let mut seed = 71u32;
    let mut tested = 0;
    let mut invalid = 0u32;
    let mut tags = [false; 256];
    let mut edges = [0u32; 16];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if let Err(p) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            invalid += u32::from(wire(seed, i));
            tags[seed.to_le_bytes()[0] as usize] = true;
            sample(
                i,
                seed,
                &mut file,
                &mut cx,
                &declared,
                &mut styles,
                &mut folded,
                &mut quiet,
            )
        })) {
            eprintln!(
                "first differing input ordinal {i}, generator word {seed}, {:?}",
                file.components[0].view
            );
            std::panic::resume_unwind(p);
        }
        if let Some(n) = edges.get_mut((i % 64) as usize) {
            *n += 1;
        }
        tested += 1;
    }
    let tags = tags.iter().filter(|v| **v).count();
    assert_eq!(tags, 256);
    assert!(invalid > 0 && invalid < tested);
    assert!(edges.iter().all(|n| *n > 0));
    println!("design_rows control boundaries {edges:?}");
    println!("design_rows generated {tested} seed 71 invalid {invalid} tags {tags}");
}
