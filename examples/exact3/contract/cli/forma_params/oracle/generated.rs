// Generated cases exercise the shipping Rust implementation. The private
// decoder is included verbatim by the same extractor as the fixture oracle.
use contract::{forma_levels as level_api, forma_params, forma_uses};
use exact_plan::{Opcode, Operand, Plan};
mod loans;
use serde_json::Value;
include!("reference_span.rs");
mod k {
    include!("abi/forma.rs");
}
include!("reference_reads.rs");

fn next(s: &mut u64) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s as u32
}

fn compare_code(p: &Plan, bytes: &[u8], serial: usize) -> bool {
    let r = reads(p, bytes);
    let mut buf = [0u32; 4096];
    let used = k::cli_fp_reads(p.read_code(bytes).0, p.strings.len() as u32, &mut buf).unwrap();
    assert!(used >= 0, "{serial} code {bytes:?}, refusal {used}");
    let mut cursor = 0;
    for (slot, rd) in std::iter::once((None, &r)).chain(r.stores.iter().map(|(s, r)| (Some(*s), r)))
    {
        if let Some(slot) = slot {
            assert_eq!(
                buf[cursor..cursor + 2],
                [34, slot as u32],
                "store {serial} {bytes:?}"
            );
            cursor += 2;
        }
        let first = cursor;
        while cursor < used as usize && buf[cursor] != 34 {
            cursor += 2
        }
        let values = |tag| {
            buf[first..cursor]
                .chunks_exact(2)
                .filter(move |v| v[0] == tag)
                .map(|v| v[1] as usize)
        };
        assert!(
            values(2)
                .map(|i| p.strings.get(i).unwrap())
                .eq(rd.strings.iter().copied())
                && values(6).eq(rd.slots.iter().copied())
                && values(7).eq(rd.derives.iter().copied())
                && (cursor - first) / 2 == rd.strings.len() + rd.slots.len() + rd.derives.len(),
            "read {serial} {bytes:?} K {:?} Rust {:?} {:?} {:?}",
            &buf[..used as usize],
            rd.strings,
            rd.slots,
            rd.derives
        );
    }
    assert_eq!(cursor, used as usize, "length {serial} {bytes:?}");
    r.strings
        .iter()
        .any(|s| forma_uses::names(s, p.strings.get(0).unwrap()))
}

fn instruction(buf: &mut Vec<u8>, tag: u8, seed: &mut u64, n: u32) {
    buf.push(tag);
    let Some(op) = Opcode::from_wire(tag) else {
        return;
    };
    for kind in op.operands() {
        let x = next(seed);
        match kind {
            Operand::U8 | Operand::Enum(_) => buf.push(x as u8),
            Operand::U16 => {
                buf.extend_from_slice(&(if x & 1 == 0 { x % 5 } else { x } as u16).to_le_bytes())
            }
            Operand::F64 => {
                let bits = [
                    0,
                    1 << 63,
                    0x7ff0000000000000,
                    0xfff0000000000000,
                    0x7ff8000000000001,
                    1,
                    *seed,
                ][x as usize % 7];
                buf.extend_from_slice(&bits.to_le_bytes())
            }
            Operand::Str if x & 3 != 0 => buf.extend_from_slice(&(x % n).to_le_bytes()),
            _ => buf.extend_from_slice(&x.to_le_bytes()),
        }
    }
}

mod stock_expr {
    include!("stock_expr.rs");
    pub fn resolve(e: &contract_syntax::Expr) -> (Vec<String>, Vec<contract_syntax::Span>) {
        let mut names = Vec::new();
        let mut spans = Vec::new();
        strings(e, &mut names);
        literal_spans(e, &mut spans);
        (names, spans)
    }
}
use k as cli_k;
use loans as fp;
include!("visitor.rs");

fn compare_expr(text: &str, serial: usize) {
    use contract_syntax::{Expr as E, Span, TemplatePart as T};
    let at = |n| Span::at(n, 2, 3, 4);
    let lit = |n| E::Str(text.to_owned(), at(n));
    let tpl = |n| E::Template(vec![T::Text("pre".into()), T::Text(text.into())], at(n));
    let dyn_tpl = || E::Template(vec![T::Text(text.into()), T::Expr(lit(4))], at(5));
    let item = match serial % 6 {
        0 => lit(1),
        1 => E::Ternary(Box::new(lit(1)), Box::new(tpl(2)), Box::new(lit(3)), at(6)),
        2 => E::Match {
            subject: Box::new(dyn_tpl()),
            some: Box::new(lit(7)),
            none: Box::new(tpl(8)),
            var: "x".into(),
            span: at(9),
        },
        3 => E::List(vec![], at(10)),
        4 => E::None(at(11)),
        _ => dyn_tpl(),
    };
    let expr = if serial % 5 == 0 {
        E::List(vec![dyn_tpl(), item, tpl(13)], at(14))
    } else {
        item
    };
    let (stock_names, stock_spans) = stock_expr::resolve(&expr);
    let mut names = Vec::new();
    let mut spans = Vec::new();
    strings(&expr, &mut names);
    literal_spans(&expr, &mut spans);
    assert_eq!(names, stock_names, "names at {serial}");
    let place = |s: &Span| (s.line, s.col, s.end_col, s.source_id);
    assert!(
        spans.iter().map(place).eq(stock_spans.iter().map(place)),
        "spans at {serial}"
    );
    let mut b = fp::Packet::new(0);
    let digest = |b: &mut fp::Packet, path: &str, hash: &str| k::CliFpDigest {
        file: b.string(path),
        digest: b.string(hash),
    };
    let table = [("x", "first"), ("x", text), ("y", "")];
    let rows = table.map(|(path, hash)| digest(&mut b, path, hash));
    let compiled: std::collections::HashMap<_, _> = table.into_iter().collect();
    let fresh = [
        (text, "first"),
        ("x", if serial % 2 == 0 { text } else { "first" }),
        ("y", if serial % 3 == 0 { "same" } else { "" }),
    ];
    let loaded = fresh.map(|(path, hash)| digest(&mut b, path, hash));
    let index = fresh
        .iter()
        .position(|(path, hash)| compiled.get(path).is_some_and(|d| d != hash));
    assert_eq!(
        k::cli_fp_changed(&b.0, &rows, &loaded).unwrap(),
        index.map_or(u32::MAX, |i| i as u32),
        "digest {serial}"
    );
}

use forma_params::AppParams;
use fp::Packet;
include!("library.rs");
fn compare_library(text: &str, i: usize, design: &exact_forma::Design, buf: &mut [u8]) {
    let value = match i % 6 {
        0 => format!("calc({text} space.md + radius.sm + space.md)"),
        1 => " base2 ".into(),
        2 => format!("base2 {text} base"),
        3 => format!("{text}.radius.full"),
        4 => format!("{text} base2 space.md"),
        _ => text.to_string(),
    };
    let app = AppParams {
        library: vec![(
            text.into(),
            "entry".into(),
            contract_lower::anatomy::Described {
                parts: vec![(text.into(), vec!["x".into(), text.into()], i % 2 == 0)],
                variants: vec![("kind".into(), vec![text.into()])],
                chain: vec![(text.into(), vec![("pad".into(), value)])],
                library: i % 3 == 1,
            },
        )],
        ..AppParams::default()
    };
    let d = (i % 101 == 0).then_some(design);
    let expected = forma_params::library(&app, d);
    let folding = contract_lower::with_package_designs(d.cloned(), &app.packages).and_then(|d| {
        exact_forma::check_design_cached(
            forma_params::laid(&d, &app, None),
            &contract_lower::forma_vocab(),
        )
        .ok()
    });
    if d.is_some() {
        assert!(folding.is_some())
    }
    let packet = fp_library_input(&app, folding.as_ref());
    let n = k::cli_library(&packet.0, buf).unwrap();
    assert!(n >= 0, "library {i} status {n}");
    let got: Value = serde_json::from_slice(&buf[..n as usize]).unwrap();
    assert_eq!(got, expected, "library {i}");
}

fn main() {
    let total = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let p = contract::compile("component App\n  view\n    text \"x\" color=\"#112233\"\n").unwrap();
    let mut seed = 0x76d2bb970b196bf3;
    let mut buf = Vec::new();
    let mut dst = vec![0; 1024];
    let mut text = String::new();
    let mut count = 0;
    let mut invalid = 0;
    let mut truncated = 0;
    let mut tags = [false; 256];
    let mut names = 0;
    let mut bare = 0;
    let base = forma_params::AppParams::default();
    let mut graph = loans::Packet::new(8);
    let empty = graph.list(&[]);
    for j in 0..8 {
        graph.put(j, empty)
    }
    let query = graph.string(p.strings.get(0).unwrap());
    graph.put(1, query);
    let names_vec: Vec<_> = p
        .strings
        .iter()
        .map(|s| {
            let x = graph.string(s);
            graph.tuple(&[x, 0])
        })
        .collect();
    let strings = graph.list(&names_vec);
    graph.put(3, strings);
    let color = graph.string("color");
    let start = graph.0.len();
    let root = std::env::current_dir().unwrap().join("generated-fixture");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("app.contract");
    std::fs::write(&path, "component App\n  view\n    text \"x\"\n").unwrap();
    std::fs::write(root.join("app.forma"),"forma t\n\ntheme\n  ink = #111111\n\ncomponent Map\n  params\n    paint: color = ink\n    painting: color = ink\n").unwrap();
    let app = forma_params::params_of(&path);
    assert_eq!(app.tokens.len(), 2);
    let pairs = loans::pairs(&app);
    let mut slots = [0; 20];
    let mut lengths = [0; 2];
    let n_lengths = k::cli_fp_index(&pairs, &mut slots, &mut lengths).unwrap() as usize;
    let vocab = contract_lower::forma_vocab();
    let mut design = level_api::Designs::parsed("d.forma", None, &app, &vocab);
    design.roles = vec!["AccentColor".into(), "-exact-secondary-label".into()];
    let mut design_data = loans::Packet::pack(&design);
    let design_bytes = design_data.0.len();
    let lib_design =
        exact_forma::parse("forma t\n\ntheme\n  base = #111111\n  base2 = base\n").unwrap();
    let mut lib_buf = vec![0; 8192];
    let mut positive = 0;
    for i in 0..total {
        buf.clear();
        let steps = next(&mut seed) % 13;
        for _ in 0..steps {
            let x = next(&mut seed);
            let op = if x & 3 == 0 {
                (x % 61) as u8
            } else {
                [2, 2, 6, 7, 28, 34, 15, 37, 38, 39, 36, 20, 21, 26, 41, 27][(x >> 28) as usize]
            };
            instruction(&mut buf, op, &mut seed, p.strings.len() as u32);
        }
        let tag = if i % 4 == 0 {
            (i >> 2) as u8
        } else {
            (next(&mut seed) % 61) as u8
        };
        tags[tag as usize] = true;
        instruction(&mut buf, tag, &mut seed, p.strings.len() as u32);
        if i % 7 == 0 {
            buf.truncate(next(&mut seed) as usize % buf.len());
            truncated += 1
        }
        let hit = compare_code(&p, &buf, i);
        graph.0.truncate(start);
        let c = graph.bytes(p.read_code(&buf).0);
        let binding = graph.tuple(&[c, color, 3, 0, empty, 5]);
        let list = graph.list(&[binding]);
        graph.put(7, list);
        let n = k::cli_fp_plan_sites(&graph.0, &mut dst).unwrap();
        let expect = if hit {
            r#"[{"site":3,"row":"color","place":5}]"#
        } else {
            "[]"
        };
        assert_eq!(&dst[..n as usize], expect.as_bytes(), "plan {i} {buf:?}");
        positive += usize::from(hit);
        text.clear();
        let name = [
            "", "a", "param.a", "A2", "é", "x.y", "_", "a-b", "🎈", "0", "a a", "aa",
        ][i % 12];
        let pieces = [
            "a.", "A2", "é", "#", "😀", "☃", "_", "--", " ", "#a", "a", "\n", "\r\n", "\u{0000}",
            "\t", "(", "()", "[", "#ffffff", ")", "\"", "\\", "param.", "x.y", "-exact-", " ",
            "🎈", "a-b", "0", "1", "aa", "a a",
        ];
        let steps = next(&mut seed) % 11;
        for j in 0..steps {
            if j == steps / 2 && i % 2 == 0 {
                text.push_str(name)
            }
            text.push_str(pieces[(next(&mut seed) & 31) as usize])
        }
        if i % 1024 < 256 {
            text.push(char::from(i as u8))
        }
        if i % 128 == 1 {
            text.push_str(&format!(", line {}", next(&mut seed)))
        }
        compare_expr(&text, i);
        compare_library(&text, i, &lib_design, &mut lib_buf);
        let mut raw = text.as_bytes().to_owned();
        if i % 16 == 0 {
            raw.push([0xff, 0x80, 0xc0, 0xed][(i >> 4) % 4]);
            invalid += 1
        }
        let valid = std::str::from_utf8(&raw).ok();
        let x = k::cli_names(&raw, name.as_bytes()).unwrap();
        let y = k::cli_bare(&raw).unwrap();
        assert_eq!(
            x,
            valid.is_some_and(|s| forma_uses::names(s, name)),
            "names {i} {raw:?} {name:?}"
        );
        assert_eq!(y, valid.is_some_and(level_api::bare), "bare {i} {raw:?}");
        names += usize::from(x);
        bare += usize::from(y);
        let mut path = loans::Packet::new(3);
        // The host lends a basename for outside paths. The only
        // generated absolute path is the filesystem root (no basename).
        let (mode, key) = if std::path::Path::new(&text).is_absolute() {
            assert_eq!(text, "/");
            (2, path.string(""))
        } else {
            (0, path.string(&text))
        };
        path.put(0, key);
        path.put(1, u32::MAX);
        path.put(2, u32::MAX);
        let got = k::cli_shown(&path.0, mode, &mut dst).unwrap();
        let expected = forma_uses::shown(text.as_ref(), ".".as_ref());
        assert_eq!(
            &dst[..got as usize],
            expected.as_bytes(),
            "shown {i} {text:?}"
        );
        let unband = contract_lower::package_unband(&text);
        let n = k::cli_fp_unband(text.as_bytes(), &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], unband.as_bytes(), "unband {i} {text:?}");
        let d = exact_forma::Diagnostic {
            id: "test",
            message: text.clone(),
            line: next(&mut seed),
            col: next(&mut seed),
        };
        let expected = forma_params::located(&d, &base, "file".as_ref());
        let n = k::cli_located(
            b"file",
            d.line,
            d.col,
            d.id.as_bytes(),
            unband.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "located {i} {d:?}");
        let data = [
            ("a", vec![text.clone()]),
            ("b", vec![name.into()]),
            ("c", vec!["a".into()]),
        ];
        let loan: Vec<_> = data.iter().map(|(k, v)| (*k, v.as_slice())).collect();
        let packet = loans::aliases(name, &loan);
        let mut ids = [0; 3];
        let n = k::cli_aliases(&packet.0, &mut ids).unwrap();
        let expected = forma_uses::aliases(name, loan.iter().copied());
        assert!(
            ids[..n as usize]
                .iter()
                .map(|j| data[*j as usize].0)
                .eq(expected.iter().map(String::as_str)),
            "aliases {i} {text:?} {name:?}"
        );
        let msg = format!("{text}{}:{}", app.tokens[i % 2].token, name);
        let expected = app.shown(&msg);
        let n = k::cli_app_params_shown(
            msg.as_bytes(),
            &pairs,
            &slots,
            &lengths[..n_lengths],
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            &dst[..n as usize],
            expected.as_bytes(),
            "spelling {i} {msg:?}"
        );
        let n =
            k::cli_fp_message(msg.as_bytes(), &pairs, &mut slots, &mut lengths, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "message {i}");
        let mut pos = [0; 4];
        let mut shown = [0; 512];
        let mut clean = [0; 512];
        let mut file = [0; 512];
        let diag = loans::diagnostics(&app);
        let expected = forma_params::located(&d, &app, "file".as_ref());
        let n = k::cli_fp_diagnose(
            &diag.0,
            d.message.as_bytes(),
            &pairs,
            b"file",
            d.id.as_bytes(),
            d.line,
            d.col,
            true,
            &mut slots,
            &mut lengths,
            &mut pos,
            &mut shown,
            &mut clean,
            &mut file,
            &mut dst,
        )
        .unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "diagnose {i}");
        let key = match i % 11 {
            0 => "AccentColor",
            1 => "SECONDARY-label",
            2 => "-exact-secondary-label",
            3 => " space.md ",
            4 => app.tokens[0].token.as_str(),
            5 => "accentcolor",
            _ => &text,
        };
        design_data.0.truncate(design_bytes);
        let key_id = design_data.string(key);
        let mut param = app.tokens[i % 2].clone();
        param.param.default = key.into();
        let id = design_data.param(&param);
        let tuple = if i % 3 == 0 {
            usize::MAX
        } else {
            seed as usize
        };
        let dark = i % 2 == 0;
        let expected = design.walk(&param, tuple, dark);
        let mut tag = [u32::MAX];
        let n = k::cli_fp_step(&design_data.0, id, tuple as u64, dark, &mut tag, &mut dst).unwrap();
        assert_eq!(
            [
                "default",
                "app-param",
                "app-token",
                "package",
                "base",
                "role"
            ][tag[0] as usize],
            expected.level,
            "level {i}"
        );
        assert_eq!(&dst[..n as usize], expected.name.as_bytes(), "walk {i}");
        let role = k::cli_fp_role(&design_data.0, key.as_bytes()).unwrap();
        assert_eq!(
            design.roles.get(role as usize).map(String::as_str),
            design.role(key),
            "role {i} {key:?}"
        );
        assert_eq!(
            k::cli_fp_reference(&design_data.0, key_id).unwrap(),
            design.reference(key),
            "reference {i} {key:?}"
        );
        let mut ir = serde_json::json!({"tokens":[{"name":text}]});
        forma_params::hide(&mut ir);
        assert_eq!(
            k::cli_hide(text.as_bytes()).unwrap(),
            ir["tokens"].as_array().unwrap().is_empty(),
            "hide {i} {text:?}"
        );
        let mut words = loans::Packet::new(1);
        let file = words.string(&text);
        let row = words.tuple(&[file, d.line, 0, d.col, 0]);
        let ids = words.list(&[row, row]);
        words.put(0, ids);
        let mut got = [0; 2];
        let x = if i % 2 == 0 { d.line } else { d.line ^ 1 };
        let n = k::cli_fp_nodes(&words.0, text.as_bytes(), x, d.col, &mut got).unwrap();
        let map = serde_json::json!({"nodes":[{"file":text,"line":d.line,"col":d.col},{"file":text,"line":d.line,"col":d.col}]});
        let stock = by_span(&map);
        let expected = stock
            .get(&(text.clone(), x.into(), d.col.into()))
            .cloned()
            .unwrap_or_default();
        assert!(
            got[..n as usize].iter().map(|&j| j as usize).eq(expected),
            "nodes {i} {text:?}"
        );
        count += 1;
    }
    assert!(positive > 0 && positive < count);
    println!(
        "{} {} {} {} {} {}",
        count,
        tags.iter().filter(|x| **x).count(),
        invalid,
        truncated,
        names,
        bare
    );
}
