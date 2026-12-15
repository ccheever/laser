// Included with the original Rust functions only in the scratch oracle.
#[test]
fn harvest_styles_vectors_generated() {
    use exact_plan::{
        ActionsRow, BindingKind, BindingsRange, BindingsRow, Code, KeyframesRow, NodesRow,
        SlotsRow, StrId, TypeKind, TypesId, TypesRow,
    };
    use std::{
        fs::File,
        io::{BufWriter, Write},
    };
    struct Stream(u64);
    impl Stream {
        fn next(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 32) as usize) % n
        }
        fn pick<'a>(&mut self, values: &'a [&str]) -> &'a str {
            values[self.next(values.len())]
        }
    }
    fn put(out: &mut impl Write, s: &[u8]) {
        out.write_all(&u32::try_from(s.len()).unwrap().to_le_bytes())
            .unwrap();
        out.write_all(s).unwrap();
    }
    let dir = std::env::var("TMPDIR").unwrap();
    let output = |name: &str| BufWriter::new(File::create(format!("{dir}/{name}.bin")).unwrap());
    let mut rng = Stream(0x349aef55);
    let mut lengths = output("lengths");
    let empty = exact_plan::Plan::default();
    let plan = crate::plan::Plan::new(&empty);
    let mut record = |s: String| {
        let r = LengthReads::of(&s);
        let answer = comparison_css(&plan, StyleId::Width, s.clone());
        let flags = (r.percent as u8) | ((r.container as u8) << 1) | ((answer.is_err() as u8) << 2);
        put(&mut lengths, s.as_bytes());
        lengths.write_all(&r.local_inset.to_le_bytes()).unwrap();
        lengths.write_all(&[flags]).unwrap();
        put(&mut lengths, answer.unwrap_or_else(|e| e).as_bytes());
    };
    for i in 0..1_000_000 {
        let n = rng.next(9999);
        let unit = rng.pick(&[
            "px", "cqmin", "CQI", "%", "e-2cqmax", "rem", "cqb", "Cqw", "CQH", "cQmax", "c\\71 w",
            "%foo", "e+5%", "", "vh",
        ]);
        let gap = rng.pick(&[" ", "\t", "\r\n", "/*//*/", "\x0c", "\n", ""]);
        let name = rng.pick(&[
            "--exact-keyboard-inset-bottom",
            "--exact-safe-area-inset-left",
            "--exact-readable-content-inset-top",
            "--exact-layout-margins-corners-inset-bottom",
            "--exact-safe-area-corners-inset-top",
            "--x",
            "--ex\\61 ct-safe-area-inset-top",
            "--α",
            "--\0",
            "-",
            "",
            "2px",
            "var(--unknown)",
        ]);
        let var = rng.pick(&["var", "VAR", "v\\61 r", "env", "calc", "x", "-var"]);
        let mut s = format!("{}{}.{}{unit}", rng.pick(&["", "+", "-"]), n, rng.next(10));
        for _ in 0..rng.next(6) {
            s = match rng.next(12) {
                0 => format!("min(10px,{gap}{s})"),
                1 => format!("'{s}'"),
                2 => format!("url({s})"),
                3 => format!("calc([{s}] + {n}%)"),
                4 => format!("/* {s} */"),
                5 => format!("{{{s}}}"),
                6 => format!("({s}; {n}cqw)"),
                _ => format!("{var}({gap}{name}, {s})"),
            };
        }
        if i % 509 == 0 {
            s.clear()
        }
        if i % 127 == 0 {
            s.push(char::from(rng.next(128) as u8))
        }
        if i % 5 == 0 {
            s.push_str(rng.pick(&[
                "/*", ";", "(", "]", "'", "\\", "\\\\", "x\\", "/*x*", "url(foo", "url('x')",
                "\"x\n", "var()", "var(--x)",
            ]))
        }
        if i % 10000 == 0 {
            s.push_str(&" ".repeat(16384))
        }
        record(s);
    }
    // Independent token compositions exercise boundaries without requiring
    // a valid expression tree. Keep the structured corpus's RNG unchanged.
    let mut tokens = Stream(0x9de278f043a1b5);
    let atoms = [
        "#",
        "#-",
        "#-5",
        "#-5%",
        "#-5cqw",
        "#-5e3CQW",
        "#-.5%",
        "#\\-5%",
        "#--",
        "@",
        "@-",
        "@-5cqw",
        "!",
        "<",
        "<!",
        "<!-",
        "<!--",
        "-->",
        "--",
        "-",
        ">",
        "url(",
        "URL( ",
        "u\\72 l(",
        "url(\\\n)",
        "url('",
        "var(",
        "VaR(",
        "v\\61 r(",
        "calc(",
        "min(",
        "(",
        ")",
        "[",
        "]",
        "{",
        "}",
        "/*",
        "*/",
        "/**/",
        "/*a*/",
        "'",
        "\"",
        "'x",
        "\"a",
        "\\",
        "\\\\",
        "\\0",
        "\\\n",
        "\\\r\n",
        "-\\\n",
        "\\29\r",
        "\\29\n",
        "\\29\r\n",
        "\\29\x0c",
        "\\000029",
        "\\0000290",
        "\\110000",
        "\\10ffff",
        "\\d800",
        "\\41 ",
        "\\)",
        "\\(",
        "\\ ",
        "\\\"",
        "%",
        "5%",
        "5cqw",
        "1e",
        "1e-2CQI",
        "123",
        ".5",
        "1",
        "0",
        "e+3",
        "+",
        ".",
        "cqw",
        "cqmin",
        "cqmax",
        "c\\71 b",
        "px",
        "x",
        "a",
        "Z",
        "é",
        "雪",
        "😀",
        "--x",
        "--exact-keyboard-inset-bottom",
        "--exact-safe-area-inset-top",
        "var(--exact-safe-area-inset-top)",
        "var(--exact-keyboard-inset-bottom)",
        " ",
        "\t",
        "\r",
        "\n",
        "\r\n",
        "\0",
        "\x0b",
        "\x0c",
        "\x01",
        "\x7f",
        ";",
        ",",
        ":",
    ];
    for i in 0..1_200_000 {
        let mut s = String::new();
        let layers = tokens.next(4);
        for _ in 0..layers {
            s.push_str(tokens.pick(&[
                "var(", "var( ", "calc(", "(", "url(", "var(--x,", "('", "(\"",
            ]));
        }
        for _ in 0..1 + tokens.next(13) {
            s.push_str(tokens.pick(&atoms));
        }
        if i % 7 == 0 {
            s.push(char::from(tokens.next(128) as u8));
        }
        for _ in 0..layers {
            s.push(')');
        }
        record(s);
    }
    lengths.flush().unwrap();
    let mut options = output("options");
    let mut p = exact_plan::Plan::default();
    let name = StrId(0);
    for (i, color) in ["red", "blue", "green", ""].into_iter().enumerate() {
        p.strings.push(color);
        if i < 2 {
            p.types.push(TypesRow {
                kind: if i == 0 {
                    TypeKind::String
                } else {
                    TypeKind::Option
                },
                elem: (i == 1).then_some(TypesId(0)),
                fields: Default::default(),
                name,
            });
        }
    }
    let zero = Code { offset: 0, len: 0 };
    p.slots.push(SlotsRow {
        name,
        ty: TypesId(1),
        init: zero,
        owner: None,
        late: false,
        persist: false,
    });
    p.actions.push(ActionsRow {
        name,
        body: zero,
        params: Default::default(),
        writes: Default::default(),
    });
    for i in 0..1_000_000 {
        let id = rng.next(4) as u8;
        let mut code = vec![];
        let mut end = 0;
        for action in [false, true] {
            let at = code.len();
            for _ in 0..rng.next(6) {
                match rng.next(5) {
                    0 => code.push(39),
                    1 => code.extend([1, 1]),
                    2 => code.extend([29, (code.len() - at + 5) as u8, 0, 0, 0]),
                    3 => code.extend([30, rng.next(24) as u8, 0, 0, 0]),
                    _ => code.push(3),
                }
            }
            if rng.next(4) == 0 {
                code.push(3)
            } else {
                code.extend([
                    2,
                    if rng.next(3) == 0 {
                        rng.next(4) as u8
                    } else {
                        id
                    },
                    0,
                    0,
                    0,
                    5,
                ]);
            }
            if action {
                code.extend([34, rng.next(2) as u8, 0, 0, 0]);
            } else {
                code.push(40);
                end = code.len();
            }
        }
        if i % 7 == 0 {
            code.truncate(rng.next(code.len() + 1));
            end = end.min(code.len());
        }
        // Every possible tag, including truncated operands. No out-of-pool Str IDs.
        if i % 11 == 0 {
            code = vec![(i / 11) as u8];
            end = 1;
        }
        if i % 101 == 1 && i % 11 != 0 {
            code = vec![2, id, 0, 0, 0, 5, 29, 13, 0, 0, 0, 3, 40, 40];
            end = code.len();
        }
        p.slots[0].init.len = end as u32;
        p.actions[0].body = Code {
            offset: end as u32,
            len: (code.len() - end) as u32,
        };
        p.code = code.into();
        let plan = crate::plan::Plan::new(&p);
        let restored = rng.next(8) == 0;
        if restored {
            plan.facts.visit_restored_slots.replace(vec![0]);
        }
        let result = crate::option_color::payload(&plan, 0);
        let answer = match result {
            Ok(None) => -1i32,
            Err(reason) => {
                assert_eq!(reason,"root background option can be restored by a browser visit; use explicit literal color alternatives");
                -2
            }
            Ok(Some(s)) => ["red", "blue", "green", ""]
                .iter()
                .position(|v| *v == s)
                .unwrap() as i32,
        };
        put(&mut options, p.code.as_ref());
        options.write_all(&[end as u8, restored as u8]).unwrap();
        options.write_all(&answer.to_le_bytes()).unwrap();
    }
    options.flush().unwrap();
    let mut frames = output("frames");
    let mut p = exact_plan::Plan::default();
    p.code = vec![2, 4, 0, 0, 0, 40].into();
    p.bindings.to_mut().push(BindingsRow {
        kind: BindingKind::Style,
        id: StyleId::Animation as u16,
        expr: Code { offset: 0, len: 6 },
        written: true,
    });
    p.nodes.to_mut().push(NodesRow {
        node_type: 0,
        parent: None,
        arm: None,
        order: 0,
        handlers: Default::default(),
        bindings: BindingsRange { start: 0, len: 1 },
        surface: None,
    });
    for j in [0, 2] {
        p.keyframes.push(KeyframesRow {
            name: StrId(j),
            css: StrId(j + 1),
        });
    }
    for i in 0..1_000_000 {
        let name = format!("pulse{}", rng.next(1000));
        let other = format!(
            "{}{}",
            char::from((i % 128) as u8),
            rng.pick(&["x", "a-b", "雪", "2", ".", "\0"])
        );
        let mut text = String::new();
        let count = if i % 200 == 0 { 9 } else { 1 + rng.next(3) };
        for j in 0..count {
            if j > 0 {
                text.push_str(rng.pick(&[",", ", ", ",\n", ",\t"]))
            }
            let target = rng
                .pick(&[&name, "fade", "probe", "none", "--x", &name])
                .to_owned();
            let time = rng.next(3001);
            let unit = rng.pick(&["ms", "s", "ms", "ms", "MS"]);
            let ease = rng.pick(&[
                "linear",
                "ease",
                "ease-in",
                "steps(2)",
                "cubic-bezier(0,0,1,1)",
                "linear(0, 0.3, 1)",
                "",
                "invalid",
            ]);
            let extra = rng.pick(&[
                "",
                " infinite",
                " 2",
                " normal",
                " alternate",
                " paused",
                " -1ms",
                " backwards",
                " forwards",
                " ???",
            ]);
            if rng.next(2) == 0 {
                text.push_str(&format!("{target} {time}{unit} {ease}{extra}"))
            } else {
                text.push_str(&format!("{time}{unit} {ease}{extra} {target}"))
            }
        }
        if i % 257 == 0 {
            text.clear()
        }
        if i % 113 == 0 {
            text.push(char::from(rng.next(128) as u8))
        }
        p.strings = Default::default();
        for s in [&name[..], "a", &other, "b", &text] {
            p.strings.push(s);
        }
        let plan = crate::plan::Plan::new(&p);
        let css = crate::keyframes::stylesheet(&plan);
        for s in [&text, &name, &other, &css] {
            put(&mut frames, s.as_bytes())
        }
    }
    frames.flush().unwrap();
}
