use contract_lower::params;
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn names(id: &str, p: &str) {
    println!(
        "names\t{}\t{}\t{}\t{}",
        hex(id),
        hex(p),
        hex(&params::token_name(id, p)),
        hex(&params::full_name(id, p))
    );
}
fn main() {
    audit_edges();
    candidates::run();
    indices();
    resolver();
    declarations();
    uses();
    projections();
    vars::templates();
    scaling::run();
    numbers();
    word::run();
    vars::run();
    timing::run();
    for id in [
        "post.contract#PostButton",
        "screens/post.contract#PostButton",
        "App",
        "",
        "#",
        "a#b#c",
        "a#",
        "é#🦀",
    ] {
        names(id, "radius");
    }
    names("", "");
    let mut seed = 1245u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        names(&format!("f{seed}.contract#C"), &format!("n{}", seed % 11));
    }
}
fn pairs(rows: &[(&str, &str)]) -> String {
    let mut blob = Vec::new();
    for (a, b) in rows {
        blob.extend((a.len() as u32).to_le_bytes());
        blob.extend((b.len() as u32).to_le_bytes());
        blob.extend(a.as_bytes());
        blob.extend(b.as_bytes());
    }
    blob.iter().map(|b| format!("{b:02x}")).collect()
}
fn flags(x: u32) -> ((bool, bool), Option<char>) {
    (
        (x & 1 != 0, x & 2 != 0),
        if x < 256 {
            None
        } else {
            char::from_u32(x >> 8)
        },
    )
}
mod word {
    use super::{flags, hex};
    include!("word.rs");
    pub fn run() {
        for s in ["", "param", "param.", "param.x", "param.x param.y param.x", "param.param.",
                  "🚦param._-!xparam.a, .param.z", "x param.é", "'param.x' #param.y", "PARAM.a", "param.\0param."] {
            let mut offsets = vec![];
            for w in param_words(s) {
                let start = (w.as_ptr() as usize - s.as_ptr() as usize) as u32;
                offsets.extend([start, start+w.len() as u32]);
            }
            println!("reads\t{}\t{}",hex(s),super::words(&offsets));
        }
        let run = |s: &str, x: u32| {
            let (g, q) = flags(x);
            let (v, q) = found(s, g, q);
            let mut rows = vec![q.unwrap_or_default() as u32];
            for (a, b, _) in v {
                rows.extend([a as u32, b as u32]);
            }
            let raw: String = rows
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .map(|b| format!("{b:02x}"))
                .collect();
            println!("found\t{}\t{x}\t{raw}", hex(s));
        };
        for s in INPUTS {
            run(s, 0);
        }
        let data = super::pairs(&[("fill", "T")]);
        for s in [
            "a param.fill b param.nope",
            "param.fill param.fill",
            "param.filler param.fill0 param.fill",
            "é param.fill param.x, param.y",
            "'param.fill'",
            "",
        ] {
            let mut bad = vec![];
            let result = written(s, PLAIN, &|n| (n == "fill").then(|| "T".into()), &mut bad);
            println!(
                "rewrite\t{}\t{data}\t{}\t{}",
                hex(s),
                hex(&result),
                hex(&bad.join("|"))
            );
        }
        for (s, x) in [
            ("param.fill", 1),
            ("x param.fill", 2),
            ("param.fill\", x", 34 * 256 + 1),
            ("\"${", 2),
            ("param.fAA9911ff.C.x", 0),
            ("param.", 0),
            ("éparam.x #param.y", 0),
            ("'a\\'param.x' param.z", 0),
            ("param.f123abcde.a.", 0),
            ("param.f123abcde.A.b", 0),
        ] {
            run(s, x);
        }
    }
}
mod timing {
    use super::{flags, hex, pairs};
    include!("timing.rs");
    pub fn run() {
        let pairs_in = [
            ("duration.fast", "150ms"),
            ("easing.standard", "cubic-bezier(0.2, 0, 0, 1)"),
            ("fast", "10ms"),
            ("duration.fast", "ignored"),
        ];
        let tokens: Vec<_> = pairs_in
            .iter()
            .map(|&(a, b)| (a.to_owned(), b.to_owned()))
            .collect();
        let data = pairs(&pairs_in);
        for value in ["", "fast", ". duration.fast", "duration.fast", "duration.faster", "é duration.fast, easing.standard", "'duration.fast'", "duration.fast duration.fast"] {
            let e = Expr::Str(value.into(), Span::default());
            let result = helper_literal(&e, &tokens);
            let yes = result.is_some();
            let text = match result { Some(Expr::Str(out, _)) => out, None => String::new(), _ => unreachable!() };
            println!("helper\t{}\t{data}\t{}\t{}",hex(value),yes as u32,hex(&text));
        }
        let run = |s: &str, x: u32| {
            let (g, mut q) = flags(x);
            let (value, used) = text(s, &tokens, g, &mut q).unwrap_or_default();
            let offsets: Vec<_> = used
                .iter()
                .map(|name| {
                    let mut off = 0;
                    for (n, v) in &tokens {
                        if n == name {
                            return off;
                        }
                        off += 8 + n.len() + v.len();
                    }
                    unreachable!()
                })
                .collect();
            let raw: String = std::iter::once(q.unwrap_or_default() as u32)
                .chain(offsets.into_iter().map(|n| n as u32))
                .flat_map(u32::to_le_bytes)
                .map(|b| format!("{b:02x}"))
                .collect();
            println!("motion\t{}\t{data}\t{x}\t{}\t{raw}", hex(s), hex(&value));
        };
        for s in INPUTS {
            run(s, 0);
        }
        for (s, x) in [
            ("duration.fast 1s", 1),
            ("opacity duration.fast", 2),
            ("' duration.fast", 39 * 256 + 1),
            (" duration.fast ", 3),
            ("é duration.fast fast duration.fast '", 0),
        ] {
            run(s, x);
        }
        for s in [
            "top",
            "bottom",
            "left",
            "right",
            "width",
            "min-width",
            "max-width",
            "height",
            "min-height",
            "max-height",
            "margin",
            "padding",
            "flex-basis",
            "gap",
            "opacity",
            "",
        ] {
            let supported = "opacity, colour";
            println!(
                "layout\t{}\t{}\t{}",
                hex(s),
                hex(supported),
                hex(&layout_property_refusal(s, supported).unwrap_or_default())
            );
        }
        for base in ["animation", "transition", "other"] {
            for suffix in [
                "",
                "-duration",
                "Duration",
                "-delay",
                "Delay",
                "-timing-function",
                "TimingFunction",
                "Time",
            ] {
                let key = format!("{base}{suffix}");
                println!("row\t{}\t{}", hex(&key), row(&key));
            }
        }
        for key in [
            "-exact-exit-animation",
            "-exact-layout-transition",
            "-delay",
            "",
        ] {
            println!("row\t{}\t{}", hex(key), row(key));
        }
    }
}

mod vars {
    use super::{flags, hex, pairs};
    struct Tokens {
        parsed: bool,
        names: Vec<(&'static str, &'static str)>,
    }
    impl Tokens {
        fn declares(&self, n: &str) -> bool {
            !self.parsed || self.names.iter().any(|(name, _)| *name == n)
        }
    }
    include!("vars.rs");
    pub fn templates() {
        let tokens = Tokens {
            parsed: true,
            names: vec![("ink", ""), ("space.row", "")],
        };
        let table = pairs(&tokens.names);
        for (a, b, c) in [
            ("var(--in", "", ")"),
            ("var(--ink", "", ")"),
            ("VAR(--", "", ") "),
            (" var(--sp", "a", "ow)"),
            ("var(--", "$", "k)"),
            ("var(--", "·", "k)"),
            ("var(--in", "", "k)"),
            ("var(--s", "", "w)"),
            ("var(--s", "", ".w)"),
            ("var(--", "", ", red)"),
            ("var(--", "", " )"),
            ("var( --", "", ")"),
            ("", "", ")"),
            ("var(--", "", ""),
            ("var(--x", "", ")"),
        ] {
            let mut parts = vec![
                TemplatePart::Text(a.into()),
                TemplatePart::Expr(contract_syntax::Expr::Str(
                    "hole".into(),
                    Default::default(),
                )),
                TemplatePart::Text(b.into()),
                TemplatePart::Text(c.into()),
            ];
            let data = pairs(&[("t", a), ("e", ""), ("t", b), ("t", c)]);
            let ok = completed(&mut parts, &tokens);
            let mut rows = vec![];
            if ok {
                for part in parts {
                    match part {
                        TemplatePart::Expr(_) => rows.extend([1, 0, 0]),
                        TemplatePart::Text(s) => {
                            let (i, off) = if a.ends_with(&s) {
                                (0, a.len() - s.len())
                            } else if b == s {
                                (2, 0)
                            } else {
                                (3, 0)
                            };
                            rows.extend([i, off as u32, (off + s.len()) as u32])
                        }
                    }
                }
            }
            println!("template\t{data}\t{table}\t{ok}\t{}", super::words(&rows));
        }
    }

    pub fn run() {
        for s in ["", "var", "var(", "var(-", "var(--", "var( --ink , x)", "var(\u{3000}--猫\u{a0})", "var(--a)b,c",
                  "var(abc", "abcd-é", "abcé--name", "éé--x", "var(-a, y)", "var(---)", "var())"] {
            println!("call\t{}\t{}", hex(s), hex(call_name(s)));
        }

        let run = |s: &str, x: u32| {
            let tokens = Tokens {
                parsed: x & 2 == 0,
                names: vec![("ink", ""), ("space.row", "")],
            };
            let ((hole, _), mut q) = flags(x);
            let mut reason = String::new();
            let mut value = String::new();
            let mut notes = String::new();
            let status = match text(s, &tokens, hole, &mut q) {
                Ok(None) => 0,
                Ok(Some((v, f))) => {
                    value = v;
                    notes = f.join("|");
                    1
                }
                Err(Why::Unnamed) => 2,
                Err(Why::Computed) => 3,
                Err(Why::Unknown(n, f)) => {
                    reason = n;
                    4 + f as u32
                }
            };
            let (whole, fb) = contract_lower::var_tokens::whole_var(s).unwrap_or_default();
            println!(
                "var\t{}\t{}\t{x}\t{status}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                hex(s),
                pairs(&tokens.names),
                q.unwrap_or_default() as u32,
                hex(&value),
                hex(&reason),
                hex(&notes),
                reads_owner(s),
                hex(&whole),
                fb as u32
            );
        };
        for s in INPUTS {
            run(s, 0);
        }
        for (s, x) in [
            ("xvar(--ink)", 0),
            ("var(--ink0)", 0),
            ("var(--inked, blue)", 0),
            (" var(--ink)", 0),
            ("var(--", 1),
            ("var(", 1),
            ("var(--ink,", 1),
            ("var(--inc,red)", 2),
            ("var(--inc,red)", 0),
            ("var(--ink, \"(,\")", 0),
            ("var(--ink, a) var(--ink,b)", 0),
            ("var(--ink, a) var(ink) '", 0),
            ("var(--ink) 'var(--x)", 39 * 256),
            ("var(--exact-safe-area-corners-inset-top-other, 0px)", 0),
            ("\u{3000}vAr(\u{a0}--ink \t)\n", 0),
            ("var(--unknown) var(--exact-keyboard-inset-bottom)", 0),
            ("var(--unrelated-top)", 0),
            ("'var(--exact-safe-area-inset-left)'", 0),
            ("'literal' var(--exact-safe-area-inset-top)", 0),
            ("' var(--exact-keyboard-inset-bottom)", 0),
            ("var(--ink,)", 0),
            ("1px solid var(--missing)", 0),
            ("0 var(--space.row)", 0),
            ("1px solid var(--ink)", 0),
            ("var(--ink, nested(1)", 0),
            ("var(--ink,var(--inc))", 0),
            ("var(--ink)é", 0),
            ("var(--)", 0),
        ] {
            run(s, x);
        }
        for prefix in [
            "safe-area",
            "safe-area-corners",
            "layout-margins",
            "layout-margins-corners",
            "readable-content",
            "readable-content-corners",
        ] {
            for edge in ["top", "bottom", "left", "right", "x"] {
                run(&format!("var(--exact-{prefix}-inset-{edge}, 0px)"), 0);
            }
        }
    }
}

fn token(identity: &str, name: &str) -> params::ParamToken {
    params::ParamToken {
        token: params::token_name(identity, name),
        full: params::full_name(identity, name),
        identity: identity.into(),
        param: contract_syntax::params::ComponentParam {
            name: name.into(),
            kind: "length".into(),
            default: "1px".into(),
            attrs: vec![],
            span: Default::default(),
            default_span: Default::default(),
        },
        package: None,
        root: None,
    }
}
fn indices() {
    let ps = vec![
        token("a.contract#Card", "gap"),
        token("a.contract#Card", "gap2"),
        token("a.contract#Card", "g"),
        token("b.contract#Row", "gap"),
        token("a.contract#Card", "gap"),
    ];
    let t = |i: usize| ps[i].token.clone();
    let data = pairs(
        &ps.iter()
            .map(|p| (p.token.as_str(), p.full.as_str()))
            .collect::<Vec<_>>(),
    );
    for s in [
        String::from("no params here"),
        format!("`{}` and `{}`", t(0), t(1)),
        format!("{}{}{} param. {}", t(2), t(1), t(0), t(3)),
        format!("calc({} + {}) param.x {}", t(0), t(0), t(2)),
        format!("param.{}", t(3)),
        format!("param.é {}🦀", t(0)),
    ] {
        println!(
            "shown\t{}\t{data}\t{}",
            hex(&s),
            hex(&params::shown(&s, &ps))
        );
    }
    let mut seen = std::collections::HashMap::new();
    let (a, b) = (0..1_000_000u32)
        .find_map(|i| {
            let file = format!("f{i}.contract#C");
            seen.insert(params::token_name(&file, "x"), file.clone())
                .map(|a| (a, file))
        })
        .unwrap();
    for ids in [
        vec![&a, &b],
        vec![&a, &a],
        vec![&a, &a, &b, &b, &a],
        vec![&b, &a],
        vec![],
    ] {
        let ps: Vec<_> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let mut t = token(id, "x");
                t.param.span = contract_syntax::Span::at(1 + i as u32, 1, 2, 4);
                t
            })
            .collect();
        let data = pairs(&ids.iter().map(|id| (id.as_str(), "")).collect::<Vec<_>>());
        let mut msg = String::new();
        let mut rows = Vec::new();
        for err in params::collisions(&ps) {
            assert_eq!(err.id, "forma-param-collision");
            let start = msg.len() as u32;
            msg.push_str(&err.message);
            rows.extend([err.span.line - 1, 0, start, msg.len() as u32]);
        }
        println!("collision\t{data}\t{}\t{}", hex(&msg), words(&rows));
    }
}
fn words(rows: &[u32]) -> String {
    rows.iter()
        .flat_map(|v| v.to_le_bytes())
        .map(|b| format!("{b:02x}"))
        .collect()
}

mod scaling {
    use super::{hex, pairs};
    include!("scale.rs");
    // Rust is the oracle both for the per-column request and the final shadow.
    // Mark the literal segments here, without teaching the oracle a second parser.
    fn requests() {
        for (i, (_, column)) in scale::COLUMNS.into_iter().enumerate() {
            for value in scale::names().chain([
                "", "calc(space.sm - radius.lg)", "xspace.md space.md-x space.md_",
                "var(--space.md,space.xs)", "🦀 space.lg+radius.sm", "(space.xl,space.md)",
            ]) {
                let out = scale::substitute(value, column).unwrap();
                let rows = [0, value.len() as u32, 0, out.len() as u32];
                println!("plan\t{}\t{i}\t0\t{}\t{}\t\t", hex(value), super::words(&rows), hex(&out));
            }
            for (value, items) in [
                ("", vec![]),
                ("0px 0px #111", vec![]),
                ("space.xs", vec!["space.xs"]),
                ("0px space.md 0px space.sm", vec!["space.md", "space.sm"]),
                ("space.sm,space.sm", vec!["space.sm", "space.sm"]),
                ("inset space.md\tcalc(space.sm + 2px) red", vec!["space.md","calc(space.sm + 2px)"]),
                ("🦀\u{3000}radius.sm\u{a0}space.lg, red", vec!["radius.sm","space.lg"]),
                ("min(space.md, 4px) max(space.sm, 2px)", vec!["min(space.md, 4px)", "max(space.sm, 2px)"]),
                ("clamp(0px, space.lg, 18px)", vec!["clamp(0px, space.lg, 18px)"]),
                ("CaLc(space.xl) CLAMP(0px, radius.md, 50px)", vec!["CaLc(space.xl)", "CLAMP(0px, radius.md, 50px)"]),
                ("cal(space.md) calcX(space.md) m(space.md) MINIMUM(space.xs)", vec![]),
                ("asset(space.md) rgba(1, 2, 3, 1) spaces.md", vec![]),
                ("calc(1px + 0px) space.md-long 0 8px", vec![]),
                ("extra) space.xs 0", vec!["space.xs"]),
                ("x( space.md, space.sm", vec![]),
                ("calc(space.md * space.lg)", vec!["calc(space.md * space.lg)"]),
                ("calc(space.md", vec!["calc(space.md"]),
            ] {
                let mut pos = 0;
                let mut data = String::new();
                let mut rows = vec![];
                let mut replies = vec![];
                let mut ok = true;
                for item in items {
                    assert!(scale::is_length_item(item) && !scale::named_in(item).is_empty());
                    let start = pos + value[pos..].find(item).unwrap();
                    pos = start + item.len();
                    let expr = format!("calc({})", scale::substitute(item, column).unwrap());
                    let at = data.len();
                    data.push_str(&expr);
                    rows.extend([start as u32, pos as u32, at as u32, data.len() as u32]);
                    match scale::fold(&expr) {
                        Some(n) => replies.push(n.to_bits()),
                        None => ok = false,
                    }
                }
                let result = scale::fold_lengths(value, |name| scale::of(name, column).map(scale::css));
                assert_eq!(result.is_some(), ok, "{i} {value:?}");
                println!("plan\t{}\t{i}\t{}\t{}\t{}\t{}\t{}",hex(value),if ok {1} else {2},
                    super::words(&rows),hex(&data),super::words(&replies),hex(&result.unwrap_or_default()));
            }
        }
    }
    pub fn run() {
        requests();
        let mut cx = LowerCx {
            scale_declared: vec![],
        };
        use forma::Kind;
        for (kind, inputs) in [
            (Kind::Length, vec![]),
            (Kind::Length, vec!["", "  ", "", "4px", "4px"]),
            (
                Kind::Length,
                vec![
                    "  calc(space.md - 12px)  ",
                    "4px",
                    "calc(space.sm - 4px)",
                    "2px",
                ],
            ),
            (
                Kind::Length,
                vec![
                    "space.md",
                    "calc(2 * space.sm)",
                    "calc(space.md - 4px)",
                    "calc(unknown)",
                ],
            ),
            (
                Kind::BoxShadow,
                vec![
                    "0px space.sm space.md #000",
                    "0px 8px 16px #000",
                    "space.md #aaa",
                ],
            ),
            (
                Kind::TextShadow,
                vec![
                    "0px 0px calc(space.md - 10px) red",
                    "space.sm space.md #000",
                ],
            ),
        ] {
            let values = inputs.into_iter().map(String::from).collect::<Vec<_>>();
            let result = expanded(kind, &values);
            let projection = column_pairs(kind, &values);
            let table = pairs(
                &projection
                    .iter()
                    .map(|(k, v)| (*k, v.as_str()))
                    .collect::<Vec<_>>(),
            );
            let flat = pairs(&result.iter().map(|s| (s.as_str(), "")).collect::<Vec<_>>());
            for px in result
                .iter()
                .map(String::as_str)
                .chain(["none", "-2px", "4px"])
            {
                println!(
                    "columns\t{table}\t{}\t{flat}\t{}",
                    hex(px),
                    hex(&place(kind, &values, px).unwrap_or_default())
                );
            }
        }
        for (i, (key, n)) in sizes().enumerate() {
            println!("size\t{i}\t{}", hex(&format!("{key}={n}")));
        }
        println!("size\t9\t");
        for a in scale::names().chain([
            "",
            "other",
            "Space.md",
            "space.md.foo",
            "calc(space.md - 12px)",
            "  space.md\u{a0}",
        ]) {
            for given in [vec![], vec!["other", "space.md"], vec![a]] {
                let table = pairs(&given.iter().map(|&s| (s, "")).collect::<Vec<_>>());
                declare(&mut cx, given.iter().map(|s| s.to_string()).collect());
                println!(
                    "scale\t{}\t{table}\t{}",
                    hex(a),
                    hex(&values(&cx, a).unwrap_or_default().join("|"))
                );
            }
        }
        for n in [
            0.0,
            -0.0,
            1.0,
            -2.0,
            5.6,
            1.25,
            f32::MIN_POSITIVE,
            f32::MAX,
            f32::INFINITY,
            f32::NAN,
            f32::from_bits(1),
        ] {
            println!("px\t{}\t{}", n.to_bits(), hex(&px(n)));
        }
    }
}

fn numbers() {
    use contract_syntax::params::{ParamAttr, ParamValue};
    let bits = |x: u64| words(&[x as u32, (x >> 32) as u32]);
    for s in [
        None,
        Some(""),
        Some("0..40"),
        Some(" \u{2003}-2 .. 1.5 "),
        Some("2..1"),
        Some("1..1"),
        Some("0.1..0.2"),
        Some("NaN..4"),
        Some("-inf..infinity"),
        Some("1.."),
        Some("..1"),
        Some("0...5"),
        Some("7..8..9"),
        Some("2e33..3e33"),
    ] {
        let mut p = token("app.contract#App", "radius").param;
        if let Some(s) = s {
            p.attrs.push(ParamAttr {
                name: "range".into(),
                value: ParamValue::Str(s.into()),
                span: Default::default(),
            });
        }
        let (status, want, why) = match params::range(&p) {
            None => (3, String::new(), String::new()),
            Some(Err(e)) => (1, String::new(), hex(&e)),
            Some(Ok((a, b))) => (0, bits(a.to_bits()) + &bits(b.to_bits()), String::new()),
        };
        println!(
            "range\t{}\t{}\t{status}\t{want}\t{why}",
            s.is_some(),
            hex(s.unwrap_or(""))
        )
    }
    let mut vs: Vec<_> = [
        "", "0", "  -0 ", "1.5", "-1e+8", "NaN", "inf", "∞", " 1px", "0x34", "-.5", "3.",
    ]
    .iter()
    .map(|&s| ParamValue::Str(s.into()))
    .collect();
    vs.extend([1.0, -0.0, f64::from_bits(0x7ff8000000000001)].map(ParamValue::Number));
    for v in vs {
        let (tag, n, s) = match &v {
            ParamValue::Number(n) => (0, n.to_bits(), ""),
            ParamValue::Str(s) => (1, 0, s.as_str()),
        };
        let result = params::number(&v);
        println!(
            "number\t{tag}\t{}\t{}\t{}\t{}",
            bits(n),
            hex(s),
            result.is_none() as u32,
            bits(result.unwrap_or_default().to_bits())
        );
    }
}

fn resolver() {
    for ids in [
        vec![],
        vec!["a#Card"],
        vec!["z#Card", "b#Card", "a#Card", "x#Card", "b#Card"],
    ] {
        let params = [
            token("b#Card", "gap"),
            token("b#Card", "gap"),
            token("a#Other", "ink"),
            token("C", "x"),
        ];
        let components: Vec<_> = ids.iter().map(|s| s.to_string()).collect();
        let index = params::Resolver::new(&params, &components);
        let data = bindings(&params, &ids);
        for entries in [
            vec![],
            vec![
                "Card.gap",
                "b#Card.gap",
                "Other.ink",
                "a#Other.ink",
                "C.x",
                "C.x",
                "é",
                "Card.gap",
            ],
            vec![
                "Other.ink",
                "missing",
                "Card.gap",
                "a#Card.gap",
                "Other.ink",
                "Other.ink",
            ],
        ] {
            let mut design = exact_forma::Design::default();
            for (i, name) in entries.iter().enumerate() {
                let at = exact_forma::At {
                    value: name.to_string(),
                    line: 1 + i as u32,
                    col: 2,
                };
                design.params.push(exact_forma::Token {
                    name: at.clone(),
                    value: at,
                    kind: None,
                    whens: vec![],
                    meta: vec![],
                });
            }
            let lines = index.lines(&design);
            let errors = params::entry_errors(&design, &params, &components);
            let warnings = params::unknown(&design, &params, &components, 42);
            let mut msg = String::new();
            let mut rows = vec![];
            for entry in &design.params {
                let at = &entry.name;
                let id = index
                    .resolve(&at.value)
                    .ok()
                    .map(|p| params.iter().position(|x| std::ptr::eq(x, p)).unwrap() as u32)
                    .unwrap_or(u32::MAX);
                let start = msg.len() as u32;
                let status =
                    if let Some((_, col, e)) = errors.iter().find(|(l, _, _)| *l == at.line) {
                        assert_eq!(*col, at.col);
                        msg.push_str(&e.message);
                        match e.id {
                            "forma-param-ambiguous" => 3,
                            "forma-param-twice" => 4,
                            _ => unreachable!(),
                        }
                    } else if let Some(e) = warnings.iter().find(|e| e.span.line == at.line) {
                        assert_eq!(
                            e.span,
                            contract_syntax::Span::at(
                                at.line,
                                at.col,
                                at.col + at.value.len() as u32,
                                42
                            )
                        );
                        assert_eq!(e.id, "forma-param-unknown");
                        msg.push_str(&e.message);
                        1
                    } else {
                        assert!(std::ptr::eq(
                            lines[params[id as usize].token.as_str()],
                            entry
                        ));
                        0
                    };
                rows.extend([status, id, start, msg.len() as u32]);
            }
            println!(
                "entries\t{data}\t{}\t{}\t{}",
                pairs(&entries.iter().map(|e| (*e, "")).collect::<Vec<_>>()),
                words(&rows),
                hex(&msg)
            );
        }
        for name in [
            "Card.gap",
            "b#Card.gap",
            "a#Card.gap",
            "Other.ink",
            "Other",
            "Card.bogus",
            "C.x",
            "",
            "é",
            &params[0].token,
        ] {
            let (status, ordinal, msg) = match index.resolve(name) {
                Ok(p) => (
                    0,
                    params.iter().position(|t| std::ptr::eq(t, p)).unwrap() as u32,
                    String::new(),
                ),
                Err(e) => (
                    match e.id {
                        "forma-param-unknown" => 1,
                        "forma-param-ambiguous" => 3,
                        _ => unreachable!(),
                    },
                    u32::MAX,
                    e.message,
                ),
            };
            println!(
                "resolve\t{data}\t{}\t{status}\t{ordinal}\t{}\t{}",
                hex(name),
                hex(&msg),
                index.names_a_param(name) as u32
            );
        }
    }
    for (s, count) in [
        ("", 0),
        ("var(--ink, #111)", 1),
        ("VAR( --ink , rgb(0,0,0))", 2),
        ("var(--x,)", 3),
        ("var(--x)", 52),
        ("x", 1),
        ("var(ünicode, 1)", 2),
        ("abcéname", 1),
        ("var(", 1),
    ] {
        let values = vec![(Default::default(), s.to_string()); count];
        let warning = contract_lower::var_tokens::fallback_warning(&values);
        if let Some(w) = &warning {
            assert_eq!(w.id, "forma-var-fallback");
        }
        println!(
            "warning\t{}\t{count}\t{}",
            hex(s),
            hex(&warning.map(|w| w.message).unwrap_or_default())
        );
    }
}

fn declarations() {
    use contract_syntax::params::{ParamAttr, ParamValue};
    for kind in [
        "length",
        "number",
        "icon",
        "color",
        "type",
        "family",
        "duration",
        "easing",
        "box-shadow",
        "text-shadow",
        "Length",
        "",
    ] {
        let mut cases = vec![
            vec![],
            vec![("control", "slider")],
            vec![("control", "select"), ("options", "a|b")],
            vec![
                ("control", "token"),
                ("range", "0..2"),
                ("step", "0.1"),
                ("priority", "3"),
            ],
            vec![
                ("control", "zzz"),
                ("options", "a|b"),
                ("range", "2..1"),
                ("step", "inf"),
                ("priority", "0"),
            ],
        ];
        if kind == "length" {
            for (k, v) in [
                ("control", "select"),
                ("control", "color"),
                ("options", ""),
                ("option", "a"),
                ("step", "0"),
                ("step", "-1"),
                ("step", "abc"),
                ("step", "NaN"),
                ("priority", "1"),
                ("priority", "2"),
                ("priority", "1.5"),
                ("priority", "4"),
                ("priority", "-1"),
                ("range", "0..40"),
            ] {
                cases.push(vec![(k, v)]);
            }
            cases.push(vec![("rang", "bad")]);
            cases.push(vec![("control", "stepper"), ("control", "bad")]);
        }
        for attrs in cases {
            let mut p = token("app.contract#Card", "radius");
            p.param.kind = kind.into();
            p.param.attrs = attrs
                .iter()
                .map(|&(k, s)| ParamAttr {
                    name: k.into(),
                    value: ParamValue::Str(s.into()),
                    span: Default::default(),
                })
                .collect();
            let (errors, bad) = params::declared(std::slice::from_ref(&p));
            let mut msg = String::new();
            let mut rows = vec![];
            for e in errors {
                msg.push_str(&e.message);
                rows.extend([
                    match e.id {
                        "forma-param-kind" => 1,
                        "forma-param-control" => 2,
                        "forma-param-range" => 3,
                        "forma-param-step" => 4,
                        "forma-param-priority" => 5,
                        _ => unreachable!(),
                    },
                    msg.len() as u32,
                ]);
            }
            assert_eq!(bad == [0], rows.first() == Some(&1));
            println!(
                "declared\t{}\t{}\t{}\t{}\t{}",
                hex(&p.full),
                hex(kind),
                pairs(&attrs),
                hex(&msg),
                words(&rows)
            );
        }
    }
}

fn uses() {
    for (a, b, c, read) in [
        ("param.b", "param.c", "1px", "param.a"),
        ("param.c", "1px", "param.b", "param.a"),
        ("param.b", "param.a", "1px", "param.c"),
        ("param.b", "param.a", "1px", "param.b"),
        ("param.a", "1px", "1px", "1px"),
        ("param.c", "param.a", "1px", "param.b"),
        ("1px", "1px", "1px", "param.a param.c"),
        ("1px", "1px", "1px", "param.a-long"),
    ] {
        let source = format!(
            "component App\n  params\n    a: length = \"{a}\"\n    b: length = \"{b}\"\n    c: length = \"{c}\"\n  view\n    column padding=\"{read}\"\n      text \"x\"\n"
        );
        let mut f = contract_syntax::parse(&source).unwrap();
        let _errors = params::rewrite(&mut f);
        let ps = params::tokens(&f);
        let rows = ps
            .iter()
            .map(|p| (p.token.as_str(), p.param.default.as_str()))
            .collect::<Vec<_>>();
        let contract_syntax::Node::Element { attrs, .. } = &f.components[0].view[0] else {
            unreachable!()
        };
        let contract_syntax::Expr::Str(s, _) = &attrs[0].value else {
            unreachable!()
        };
        let missing: Vec<_> = params::unused(&f)
            .iter()
            .map(|err| {
                assert_eq!(err.id, "forma-param-unused");
                ps.iter().position(|p| p.param.span == err.span).unwrap() as u32
            })
            .collect();
        println!("uses\t{}\t{}\t{}", pairs(&rows), hex(s), words(&missing));
    }
}

fn projections() {
    let src = "component App\n  params\n    x: length = \"4px\"\n    y: number = \"2\"\n  view\n    text \"t\"\ncomponent Card\n  params\n    ink: color = \"red\"\n  view\n    text \"t\"\n";
    for id in [None, Some(""), Some("a#b#App"), Some("é.contract#App")] {
        let mut f = contract_syntax::parse(src).unwrap();
        f.components[0].params.identity = id.map(str::to_owned);
        let ids = params::identities(&f);
        let input = pairs(&[("App", id.unwrap_or("")), ("Card", "")]);
        println!(
            "identity\t{input}\t{}\t{}\t{}",
            id.is_some() as u32,
            hex(&ids[0]),
            hex(&ids[1])
        );
        let mut msg = String::new();
        let mut offsets = vec![];
        let ps = params::tokens(&f);
        let data = pairs(
            &ps.iter()
                .map(|p| (p.identity.as_str(), p.param.name.as_str()))
                .collect::<Vec<_>>(),
        );
        let mut pos = 0;
        for p in ps {
            let at = msg.len();
            msg.push_str(&p.token);
            let full = msg.len();
            msg.push_str(&p.full);
            let key = pos + 8;
            let split = key + p.identity.len();
            offsets.extend([
                key as u32,
                split as u32,
                at as u32,
                full as u32,
                msg.len() as u32,
            ]);
            pos = split + p.param.name.len();
        }
        println!("tokens\t{data}\t{}\t{}", hex(&msg), words(&offsets));
    }
    for theme in [
        "  duration.fast = 150ms\n  easing.standard = cubic-bezier(0.2, 0, 0, 1)\n",
        "  ink = #112233\n  space.row = 12px\n",
        "  ink = #123456\n  duration.slow = 350ms\n  radius.md = 8px\n",
    ] {
        let design = format!("forma t\n\ntheme\n{theme}");
        let folding = exact_forma::check_design(
            exact_forma::parse(&design).unwrap(),
            &contract_lower::forma_vocab(),
        )
        .unwrap();
        let kinds = pairs(
            &folding
                .tokens
                .iter()
                .map(|t| (t.kind.name(), if t.values.is_empty() { "" } else { "1" }))
                .collect::<Vec<_>>(),
        );
        let tokens = contract_lower::motion::tokens(Some(&design), &[], &[], &[]);
        let indices: Vec<_> = tokens
            .iter()
            .map(|(name, val)| {
                folding
                    .tokens
                    .iter()
                    .position(|t| t.name == *name && t.values[0].css() == *val)
                    .unwrap() as u32
            })
            .collect();
        println!("filter\t{kinds}\t{}", words(&indices));
    }
}

fn audit_edges() {
    use contract_syntax::params::{ParamAttr, ParamValue};
    for value in [
        ParamValue::Number(f64::MAX.next_down()),
        ParamValue::Number(f64::MAX),
        ParamValue::Number(f64::INFINITY),
        ParamValue::Str("1.7976931348623155e308".into()),
        ParamValue::Str("1.7976931348623157e308".into()),
        ParamValue::Str("1.7976931348623159e308".into()),
    ] {
        let mut p = token("a#C", "x");
        p.param.kind = "number".into();
        let text = value.text();
        p.param.attrs.push(ParamAttr { name: "step".into(), value, span: Span::default() });
        let (errors, bad) = params::declared(std::slice::from_ref(&p));
        assert!(bad.is_empty());
        let mut msg = String::new();
        let mut rows = vec![];
        for e in errors {
            assert_eq!(e.id, "forma-param-step");
            msg.push_str(&e.message);
            rows.extend([4, msg.len() as u32]);
        }
        println!("declared\t{}\t{}\t{}\t{}\t{}", hex(&p.full), hex(&p.param.kind),
            pairs(&[("step", &text)]), hex(&msg), words(&rows));
    }
    for second in ["t", "u"] {
        let mut ps = [token("a#C", "p0"), token("b#C", "p1")];
        ps[0].full = "a#C.x".into();
        ps[1].full = "b#C.y".into();
        ps[0].token = "t".into();
        ps[1].token = second.into();
        let index = params::Resolver::new(&ps, &[]);
        for q in ["a#C.x", "b#C.y"] {
            let got = index.resolve(q).unwrap();
            assert!(std::ptr::eq(got, params::resolve(&ps, &[], q).unwrap()));
            let ordinal = ps.iter().position(|t| std::ptr::eq(t, got)).unwrap();
            println!("resolve\t{}\t{}\t0\t{ordinal}\t\t{}", bindings(&ps, &[]), hex(q), index.names_a_param(q) as u32);
        }
    }

    for (full, value, name, ids) in [
        ("a#foo", "param.f00000000.foo.bar", "foo", vec![]),
        ("a#Card.r", "", "a#Card.r", vec!["a#Card"]),
        ("a#foo", "t", "foo", vec!["a#foo"]),
        ("a#foo", "t", "foo", vec![""]),
        ("a#foo", "t", "a#foo", vec![]),
        ("a#Card.r", "", "Card.r", vec![]),
        ("a#Card.r", "T", "Card.r", vec!["", "b#Card"]),
        ("a#Card.r", "", "", vec![]),
        ("a#.x", "t", ".x", vec![]),
        ("a#C.x", "\0", "C.x", vec![]),
    ] {
        let mut p = token("a#Card", "r");
        p.full = full.into();
        p.token = value.into();
        p.param.default = "4px".into();
        let ps = [p];
        let components: Vec<_> = ids.iter().map(|s| s.to_string()).collect();
        let index = params::Resolver::new(&ps, &components);
        let outcome = |r: Result<&params::ParamToken, contract_lower::LowerError>| match r {
            Ok(p) => (
                0,
                ps.iter().position(|t| std::ptr::eq(t, p)).unwrap() as u32,
                String::new(),
            ),
            Err(e) => (
                match e.id {
                    "forma-param-unknown" => 1,
                    "forma-param-ambiguous" => 3,
                    _ => unreachable!(),
                },
                u32::MAX,
                e.message,
            ),
        };
        let answer = outcome(index.resolve(name));
        assert_eq!(answer, outcome(params::resolve(&ps, &components, name)));
        let (status, ordinal, msg) = answer;
        let data = bindings(&ps, &ids);
        println!(
            "resolve\t{data}\t{}\t{status}\t{ordinal}\t{}\t{}",
            hex(name),
            hex(&msg),
            index.names_a_param(name) as u32
        );
    }
    for word in ["pa", "p", "par", "para", "param", "param.", "param.f", "pb"] {
        let mut p = token("a#C", "x");
        p.token = word.into();
        for s in ["param.foo", "éparam.fooparam.🦀"] {
            let expected = params::shown(s, std::slice::from_ref(&p));
            println!(
                "shown\t{}\t{}\t{}",
                hex(s),
                pairs(&[(word, "a#C.x")]),
                hex(&expected)
            );
        }
    }
}

fn bindings(ps: &[params::ParamToken], ids: &[&str]) -> String {
    let mut data = pairs(
        &ps.iter()
            .map(|p| (p.full.as_str(), p.token.as_str()))
            .collect::<Vec<_>>(),
    );
    for id in ids {
        let mut row = pairs(&[(id, "")]);
        row.replace_range(8..16, "ffffffff");
        data.push_str(&row);
    }
    data
}

use contract_lower::LowerError;
use contract_syntax::Span;
mod theme {
    include!("role.rs");
}
mod candidates {
    use super::{hex, pairs};
    include!("ref.rs");
    include!("vars.rs");
    struct Tokens {
        designed: bool,
        parsed: bool,
        names: Vec<(String, Option<forma::Kind>)>,
    }
    impl Tokens {
        fn declares(&self, n: &str) -> bool {
            self.names.iter().any(|(s, _)| s == n)
        }
    }
    fn kinds(_: &Attr) -> Vec<forma::Kind> {
        vec![forma::Kind::Color]
    }
    pub fn run() {
        let a = Attr {
            name: "bg".into(),
            value: contract_syntax::Expr::Str("x".into(), Span::default()),
            span: Span::default(),
            written: true,
        };
        for count in [0, 1, 19, 20, 21, 22] {
            let names = (0..count).map(|i| (format!("x{i}"), None)).collect();
            let t = Tokens {
                designed: true,
                parsed: true,
                names,
            };
            let text = refusal(&a, Why::Unknown("x".into(), false), "x", a.span, &t).message;
            let data = pairs(
                &t.names
                    .iter()
                    .map(|(name, _)| (name.as_str(), ""))
                    .collect::<Vec<_>>(),
            );
            println!("candidates\t{data}\t{}", hex(&text));
        }
    }
}
