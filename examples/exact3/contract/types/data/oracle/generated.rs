use crate::{
    dt::{ask, k},
    static_data::json_cases,
};
pub fn run() {
    let mut seed = 0xa921db33u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let pieces = [
        "",
        "0",
        "1",
        "0.5",
        "true",
        "null",
        "false",
        "-0",
        "00",
        "1E",
        "1e-",
        "1e-650",
        "1e309",
        "-",
        "2.",
        "[]",
        "{}",
        "[",
        "]",
        ":",
        "{",
        "}",
        ",",
        "\"",
        "\\",
        "\t",
        "\r\n",
        "\"a/~\"",
        "\"\\uD800\\uDC01\"",
        "\"\\uD800\"",
        "\"\\u+ABC\"",
        "\"\\uDC00\"",
        "\"\\uXxyz\"",
        "\\u",
        "π",
        "🕊",
        "🪵",
        "\"\\t\\b\\n\"",
        "\"\\\"\"",
    ];
    let path = "assets/語.json";
    let mut count = 0;
    for i in 0..1_000_000u32 {
        let a = pieces[random() % pieces.len()];
        let b = pieces[random() % pieces.len()];
        let ch = char::from(i as u8);
        let text = match i % 16 {
            0 => format!("[{a},{b}]"),
            1 => format!("{{\"{ch}\":{a},\"{ch}\":{b}}}"),
            2 => format!("\"\\u{:04X}\\u{:04X}\"", random() & 65535, random() & 65535),
            3 => format!("\"{ch}{a}{b}\""),
            4 => format!("{{\"a/~\":[{{\"\\u0061\":0,\"a\":{b}}}]}}"),
            5 => format!(
                "-{}.{}e{}",
                random(),
                random(),
                (random() % 712) as i32 - 365
            ),
            6 => format!("{}e+{ch}{a}", random()),
            7 => format!("\"a\\{ch}{a}\""),
            8 => format!("{a}{ch}{b}"),
            9 => format!("{}[{},{}]{}", " \t", a, b, "\r\n"),
            10 => format!("\"\\u{a}{ch}{b}\""),
            11 => format!("{{\"{ch}/~\": [true, {{\"x\":{a}}}], \"{ch}/~\":3}}"),
            12 => format!("{{\"😀\":{{\"🪴\":[{a}]}}}}"),
            13 => format!("{{\"x\":{a},\"y\":{b}}}"),
            14 => format!(
                "\"\\u{:04x}{ch}\\u{:04x}\"",
                0xd800 + random() % 1024,
                random() % 65536
            ),
            _ => {
                let mut v = String::new();
                for _ in 0..random() % 24 {
                    v.push_str(pieces[random() % pieces.len()])
                }
                v
            }
        };
        let mut text = if i % 157 == 0 {
            let n = random() % 68;
            format!("{}{}{}", "[".repeat(n), text, "]".repeat(n))
        } else {
            text
        };
        if i % 65536 == 0 {
            text = format!("\"{}\"", "~".repeat(65536))
        }
        assert_eq!(
            ask(k::ct_data_json, &[], text.as_bytes(), path, "", &[]),
            json_cases::answer(&text, path),
            "seed a921db33 case {i} {text:?}"
        );
        count += 1;
    }
    for tag in 128..=255u8 {
        let raw = [34, tag, 34];
        assert!(std::str::from_utf8(&raw).is_err());
        assert_eq!(ask(k::ct_data_json, &[], &raw, path, "", &[]).0, 0xfffffffe);
    }
    declarations(&mut random, count);
    println!("{count}")
}

// Compare all declaration exports. Exercise the independent Plan byte
// reader with arbitrary tags, truncated lengths and nested containers.
fn declarations(random: &mut impl FnMut() -> usize, count: u32) {
    use crate::{
        schema_input::{namespaces, source, Loan, Tree},
        static_data::declare,
        Shapes, Ty,
    };
    use contract_syntax::ast::vnext::{LoadedDataFile, StaticDataFormat};
    use contract_syntax::{Expr, Span};
    use exact_plan::Value;
    let mut files: Vec<_> = ["number", "string", "number[]", "option<string>"]
        .iter()
        .map(|ty| {
            contract_syntax::parse(&format!(
                "data item: {ty} from \"./foo.json\"\ncomponent App:\n  view:\n    text \"ok\"\n"
            ))
            .unwrap()
        })
        .collect();
    let site = Span::at(11, 2, 1, 12);
    let mut tree = Tree::default();
    tree.push(&Expr::Ident("input".into(), site));
    let mut prior = Shapes::default();
    prior
        .static_data
        .insert("input".into(), (Ty::Number, vec![3].into()));
    let mut q = Loan::new(1, "item", &Ty::Number, &prior, &[]);
    let mut shapes = Shapes::default();
    let mut bytes = Vec::new();
    for i in 0..count {
        let n = random();
        let tag = (i >> 4) as u8;
        bytes.clear();
        match i % 16 {
            0 => bytes.push(tag),
            1 => {
                bytes.extend([1, tag]);
            }
            2 => {
                bytes.extend([2, 1, 0, 0, 0, tag]);
            }
            3 => {
                bytes.extend([tag, 0, 0, 0, 0]);
            }
            4 => {
                bytes.push(0);
                bytes.extend(((n as u64) << 32 | random() as u64).to_le_bytes());
            }
            5 => {
                bytes.extend([6, 1, 0, 0, 0, tag]);
            }
            6 => {
                bytes.extend([7, 2, 0, 0, 0, 4, 5, 1, tag]);
            }
            7 => {
                bytes.resize(n % 69, 5);
                bytes.push(3)
            }
            8 => bytes.extend([0, 0, 0, 0, 0, 0, 0, 248, 127]),
            9 => {
                bytes.extend([6, 2, 0, 0, 0, 0]);
                bytes.extend((n as f64).to_le_bytes());
                bytes.push(0);
                bytes.extend((-(n as f64)).to_le_bytes());
            }
            10 => bytes = Value::str(&format!("π{n}/~")).to_bytes(),
            11 => {
                bytes.push(7);
                bytes.extend((n as u32).to_le_bytes());
            }
            12 => {
                bytes.extend([2, 3, 0, 0, 0, 0xe0, tag, 0xa0]);
            }
            13 => {
                bytes.extend([5, 6, 2, 0, 0, 0, 4, 7, 0, 0, 0, 0]);
            }
            14 => {
                bytes.push(0);
                bytes.extend((n as f64).to_le_bytes());
                bytes.truncate(n % 10)
            }
            _ => {
                for _ in 0..(n % 40) {
                    bytes.push(random() as u8)
                }
            }
        }
        q.p[13] = bytes.len() as u32;
        let expected = match Value::from_bytes(&bytes) {
            Ok(v) => (0, v.to_bytes()),
            Err(e) => {
                let mut buf = vec![0; 4];
                buf.extend(format!("`data item`: failed to decode `data input`: {e:?}").bytes());
                (13, buf)
            }
        };
        assert_eq!(
            ask(
                k::ct_data_eval,
                &q.p,
                &tree.a,
                &q.names,
                "data item",
                &bytes
            ),
            expected,
            "binding {i} {bytes:?}"
        );
        let file = &mut files[n % 4];
        let d = &mut file.names.vnext_mut().data_decls[0];
        d.name = format!("key{n}π");
        d.path = format!("./{tag:?}/~{i}.md");
        let display = format!("dir/{n}.json");
        let fmt = if i % 3 == 0 {
            StaticDataFormat::Text
        } else {
            StaticDataFormat::Json
        };
        let text = match (fmt, n % 4) {
            (StaticDataFormat::Text, _) => format!("line\n{n}"),
            (_, 0) => n.to_string(),
            (_, 1) => format!("\"{n}\""),
            (_, 2) => format!("[0,{n}]"),
            _ => "null".into(),
        };
        d.inline_expr = None;
        d.loaded = (i % 5 != 0).then(|| LoadedDataFile {
            format: fmt,
            text: text.into(),
            display_path: display.clone(),
        });
        if i % 7 == 0 {
            d.inline_expr = Some(match n % 4 {
                0 => Expr::Number(n as f64, site),
                1 => Expr::Str(display.clone(), site),
                2 => Expr::List(vec![], site),
                _ => Expr::None(site),
            })
        }
        let d = &file.data_decls()[0];
        shapes.declared.clear();
        shapes.declared.insert(format!("key{n}"));
        shapes.declared.insert(format!("key{n}β"));
        if i % 2 == 0 {
            shapes.declared.insert(d.name.clone());
        }
        let (p, b) = namespaces(&shapes);
        let expected = match declare(file, &mut shapes.clone()) {
            Err(e) if e.id == "type-duplicate-data" => (1, e.message.into_bytes()),
            _ => (0, format!("data `{}`", d.name).into_bytes()),
        };
        assert_eq!(
            ask(k::ct_data_start, &p, d.name.as_bytes(), &b, "", &[]),
            expected,
            "start {i} {p:?} {b:?}"
        );
        shapes.declared.clear();
        let t = shapes.resolve_value(&d.ty, "data").unwrap();
        let mut loan = Loan::new(0, &d.name, &t, &shapes, &[]);
        source(&mut loan, d);
        let expected = match declare(file, &mut shapes) {
            Err(e) => (
                match e.id {
                    "data-unresolved-path" => 4,
                    "data-text-type" => 5,
                    _ => panic!("{d:?} {e:?}"),
                },
                e.message.into_bytes(),
            ),
            Ok(_) if d.inline_expr.is_some() => (1, format!("data {}", d.name).into_bytes()),
            Ok(_) => (
                if fmt == StaticDataFormat::Text { 2 } else { 0 },
                display.as_bytes().to_vec(),
            ),
        };
        shapes.static_data.clear();
        assert_eq!(
            ask(
                k::ct_data_source,
                &loan.p,
                d.path.as_bytes(),
                &loan.names,
                &display,
                &[]
            ),
            expected,
            "source {i} {d:?}"
        )
    }
}
