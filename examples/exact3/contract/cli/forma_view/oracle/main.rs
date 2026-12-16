use serde_json::json;
use std::{env, hint::black_box, time::Instant};

fn filenames() -> Vec<String> {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/forma_serve.rs"
    ));
    let mut names: Vec<_> = tests
        .split('"')
        .filter(|s| s.ends_with(".tmp"))
        .map(|s| s.trim_start_matches(".exact/").to_owned())
        .collect();
    assert!(!names.is_empty());
    names.extend(
        [
            "",
            "forma-.tmp",
            "forma--.tmp",
            "forma-XY.tmp",
            "forma-x.tmp.",
            "forma-X.temp",
            "forma-a.tmP",
            "Forma-A.tmp",
            "forma-ê.tmp",
            "forma-\0.tmp",
            "forma.journal.tmp",
        ]
        .map(str::to_string),
    );
    for c in "-,/09:@AZ[\u{60}az{".chars() {
        names.push(format!("forma-{c}.tmp"))
    }
    names
}
fn main() {
    let names = filenames();
    match env::args().nth(1).as_deref() {
        Some("rust" | "k") => {
            let k = env::args().nth(1).unwrap() == "k";
            let mut hits = 0;
            let t = Instant::now();
            for _ in 0..30000 {
                for s in &names {
                    let s = black_box(s.as_str());
                    hits += if k {
                        fv_bindings::cli_fv_temp_name(s.as_bytes()).unwrap()
                    } else {
                        answers::temp_name(s)
                    } as usize;
                }
            }
            println!(
                "{}",
                json!([t.elapsed().as_nanos(), hits, names.len() * 30000])
            );
        }
        Some("replay") => replay_designs(false),
        Some("replay-scale") => replay_designs(true),
        Some("uses") => use_vectors(),
        Some("sites") => generate_uses(env::args().nth(2).unwrap().parse().unwrap()),
        Some("locations") => location_vectors(),
        Some("relocation") => generate_locations(env::args().nth(2).unwrap().parse().unwrap()),
        Some("answers") => generate_answers(env::args().nth(2).unwrap().parse().unwrap()),
        Some("asset") => asset_vectors(),
        Some("assets") => generate_assets(env::args().nth(2).unwrap().parse().unwrap()),
        Some("floats") => float_vectors(),
        Some("tuple-vectors") => tuple_vectors(),
        Some("tuples") => generate_tuples(env::args().nth(2).unwrap().parse().unwrap()),
        Some("packets") => generate_packets(env::args().nth(2).unwrap().parse().unwrap()),
        Some("scales") => generate_scales(env::args().nth(2).unwrap().parse().unwrap()),
        Some("designs") => generate_designs(env::args().nth(2).unwrap().parse().unwrap()),
        Some("stress") => {
            let mut seed = 713u64;
            let mut count = 0;
            for i in 0..1_000_000 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let mut name = format!("forma-{}-{}.tmp", seed >> 32, i);
                if i % 4 != 0 {
                    let at = seed as usize % name.len();
                    name.replace_range(at..at + 1, &char::from((seed >> 48) as u8).to_string());
                }
                assert_eq!(
                    fv_bindings::cli_fv_temp_name(name.as_bytes()).unwrap(),
                    answers::temp_name(&name),
                    "{name:?}"
                );
                count += 1;
            }
            println!("{count}");
        }
        _ => {
            let input = "forma t\ntheme\n  ink = #123\n";
            probe::check(u32::MAX, &exact_forma::parse(input), || {
                adapted_design::parse(input)
            });
            probe::check(u32::MAX - 1, &scale_index("space.md"), || {
                fv_bindings::cli_fv_scale_index(b"space.md").unwrap()
            });
            answer_probes();
            answer_vectors();
            package_vectors();
            watch_vectors();
            explain_vectors();
            base_vectors();
            shadow_vectors();
            reach_vectors();
            server_vectors();
            operations();
            icon_vectors();
            for s in &names {
                probe::check(0, &json!(answers::temp_name(s)), || {
                    json!(adapted::temp_name(s))
                });
                println!("{}", json!(["temp", s, answers::temp_name(s)]));
            }
        }
    }
}

use fv::Loan;
fn vector(op: u32, arg: u64, loan: Loan, expected: serde_json::Value) {
    probe::check(op, &expected, || loan.write(op, arg));
    let packet = loan.packet();
    let text = expected.to_string();
    let mut dst = vec![0; text.len() + 1024];
    let n = match op {
        31 => fv_bindings::cli_fv_relocate(&packet, &mut dst),
        29 | 30 => fv_bindings::cli_fv_icon_query(op, arg, &packet, &mut dst),
        _ => fv_bindings::cli_fv_write(op, arg, &packet, &mut dst),
    }
    .unwrap();
    assert!(n >= 0, "op {op}: {text}");
    dst.truncate(n as usize);
    assert_eq!(std::str::from_utf8(&dst).unwrap(), text, "op {op}");
    println!("{}", json!([op, arg, packet, text]));
}
fn answer_vectors() {
    use exact_forma::Diagnostic;
    let folding = exact_forma::check(
        "forma t\n\nicons\n  icon.a = icon(sf \"star\")\n",
        &contract_lower::forma_vocab(),
    )
    .unwrap();
    for name in ["icon.a", "icon", "", "€\n\"\\\t"] {
        let mut loan = Loan::default();
        loan.text(name);
        for icon in &folding.icons {
            loan.text(&icon.name)
        }
        vector(1, 0, loan, answers::no_token(&folding, name));
    }
    let ds = [
        Diagnostic {
            id: "forma-kind",
            message: "é\n\t\"\u{0}".into(),
            line: 0,
            col: u32::MAX,
        },
        Diagnostic {
            id: "x",
            message: "".into(),
            line: 1234,
            col: 2,
        },
    ];
    for d in &ds {
        for declared in [None, Some("owner"), Some("")] {
            let mut loan = Loan::default();
            loan.text("app");
            loan.opt(declared);
            loan.diag(d);
            vector(
                2,
                0,
                loan,
                answers::diagnostic(declared.unwrap_or("app"), d),
            );
        }
    }
    for n in 0..=ds.len() {
        let mut loan = Loan::default();
        loan.text("app.forma");
        for d in &ds[..n] {
            loan.diag(d)
        }
        vector(3, 0, loan, answers::refused("app.forma", ds[..n].to_vec()));
    }
    let mut axes =
        exact_forma::parse("forma t\n\naxes\n  zoom = a | b | c\n  density = regular | compact\n")
            .unwrap()
            .axes;
    axes.push(axes[0].clone());
    for n in 0..=axes.len() {
        for tuple in [0, 1, 2, 3, 4, 5, 6, usize::MAX] {
            let mut loan = Loan::default();
            loan.axes(&axes[..n]);
            vector(4, tuple as u64, loan, answers::modes_of(&axes[..n], tuple));
        }
    }
}
fn package_vectors() {
    use contract::forma_params::AppParams;
    let mut app = AppParams::default();
    let input = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/forma_serve_packages.rs"
    ));
    let fixture = input
        .split('"')
        .find(|s| s.starts_with("forma reading\\n") && s.contains("#112233"))
        .unwrap()
        .replace("\\n", "\n");
    for body in ["",fixture.as_str(),"forma reading\n\naxes\n  size = sm | lg\n\ntheme\n  reading.card = #111111\n    when size=lg: #777777\n","forma reading\n\naxes\n  size = sm | lg | md\n\ntheme\n  reading.card = #111111\n    when size=lg: #777777\n    when size=md: #333333\n\nicons\n  icon.a = icon(sf \"a\")\n"]{
        app.packages.clear();
        if !body.is_empty(){
            for (name,text) in [(Some("@acme/reading"),body),(None,"forma x\n\ntheme\n  reading.card = #000000\n")]{
                if name.is_none() && body.contains("when size="){break}
                app.packages.push(contract_syntax::DesignSource{path:"dir/é".into(),home:"pkg/reading.forma".into(),text:text.into(),source_id:0,bindable:false,package:name.map(String::from),root:None});
            }
        }
        vector(5,0,fv::listings(&app),packages::listed(&app));
        for paths in [true,false]{
            let mut out=json!({});
            packages::packaged(&app,&mut out,paths);
            vector(6,paths as u64,fv::listings(&app),out["packages"].clone());
        }
        for (design,name) in [("forma t\n\ntheme\n  other = 2px\n","reading.card"),("bad","other"),("forma t\n","reading.card"),(body,"reading.card"),(body,"icon.a")]{
            let file="app.forma";
            let loan=||fv::owners(&app,design,file,name);
            vector(7,0,loan(),json!(packages::about(&app,design,file,name)));
            vector(8,0,loan(),json!(packages::package_value(&app,design,name)));
            let mut rows=[json!({"name":name})];
            packages::mark(&mut rows,&app,design,file);
            rows[0].as_object_mut().unwrap().remove("name");
            vector(9,0,loan(),nonempty(rows[0].clone()));
            for own in [false,true]{
                let mut out=json!({});
                packages::fields(&app,&[(file.into(),design.into(),String::new())],file,name,&mut out,own);
                vector(10,own as u64,loan(),nonempty(out));
            }
        }
    }
}
fn nonempty(v: serde_json::Value) -> serde_json::Value {
    if v == json!({}) {
        serde_json::Value::Null
    } else {
        v
    }
}
fn explain_vectors() {
    use contract_lower::params::ParamToken;
    use contract_syntax::{params::ComponentParam, Span};
    let mut app = contract::forma_params::AppParams::default();
    app.files.push("app.contract".into());
    let dir = std::path::Path::new("fixture");
    std::fs::create_dir_all(dir).unwrap();
    let src = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/forma_serve_explain.rs"
    ));
    let input = src
        .split('"')
        .find(|v| v.contains("Card.fill = #123456"))
        .unwrap()
        .replace("\\n", "\n");
    for (line, a, b) in [
        (0, 1, 1),
        (1, 0, 1),
        (1, 2, 1),
        (1, 1, 2),
        (2, 1, 3),
        (2, 2, 3),
        (2, 1, 2),
        (2, 3, 3),
        (2, 4, 4),
        (3, 1, 2),
        (4, 1, 1),
        (5, 1, 1),
        (6, 1, 1),
        (7, 1, 1),
        (8, 1, 1),
        (9, 1, 1),
        (9, 3, 3),
    ] {
        let param = ComponentParam {
            name: "fill".into(),
            kind: "color".into(),
            default: "fallback".into(),
            default_span: Span::at(line, a, b, 0),
            attrs: vec![],
            span: Span::at(4, 6, 10, 0),
        };
        let p = ParamToken {
            token: "param.a.Card.fill".into(),
            full: "app.contract#Card.fill".into(),
            identity: "app.contract#Card".into(),
            param,
            package: None,
            root: None,
        };
        let input = match line {
            6 => input.replace("Card.fill", "Card.other"),
            7 => input.replace("Card.fill", "Cost.fill"),
            8 => input.replace("Card.fill", "Card.fill2"),
            _ => input.clone(),
        };
        let source = if line == 9 {
            "\n\n\n\n\n\n\n\né"
        } else {
            "z\r\né\r\nx\r\n"
        };
        let snap = vec![
            ("app.contract".into(), source.to_owned(), String::new()),
            ("app.forma".into(), input.clone(), String::new()),
        ];
        let file = if a == 0 { "other" } else { "app.forma" };
        vector(
            11,
            0,
            fv::param_loan(dir, file, &p, &app, &snap),
            explain::param(dir, file, &p, &app, &snap),
        );
    }
    std::fs::write(
        dir.join("app.json"),
        r#"{"app":{"id":"dev.test.icons","name":"Icons"},"host":{"ios":{},"web":{},"linux":{}}}"#,
    )
    .unwrap();
    let f = exact_forma::check(
        "forma t\n\nicons\n  icon.a = icon(sf \"star\")\n",
        &contract_lower::forma_vocab(),
    )
    .unwrap();
    for icon in &f.icons {
        vector(
            12,
            0,
            fv::draw_loan(dir, &app, icon),
            explain::draws(dir, &app, icon),
        );
    }
}

fn base_vectors() {
    use exact_kernel_style::style::scale;
    let design =
        exact_forma::parse("forma t\n\ntheme\n  space.md = 6px\n  radius.full = 20px\n").unwrap();
    for name in scale::names().chain(["other"]) {
        vector(
            14,
            0,
            fv::base_loan(name, "app.forma", &design),
            json!(row(name, "app.forma", &design)),
        );
    }
    let fixture = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/forma_base_expression.rs"
    ));
    for text in scale::names()
        .chain([
            "",
            "16px",
            "unknown",
            "xspace.md",
            "Aspace.md",
            "calc(space.md) + 1px",
            "calc(space.md * -0)",
            "calc(space.md + 2px)",
            "calc(2 * space.md)",
            "calc(space.md / 0)",
            "clamp(1px, space.md, 10px)",
            "calc(space.md / 3)",
            "max(radius.sm, 2px)",
        ])
        .chain(
            fixture
                .split('"')
                .filter(|s| s.starts_with("calc(") && s.ends_with(')')),
        )
    {
        let mut loan = Loan::default();
        loan.text(text);

        vector(13, 0, loan, json!(columns_of(text)));
    }
}

fn reach_vectors() {
    let fixture = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/forma_base_expression.rs"
    ));
    let design = fixture
        .split('"')
        .find(|s| s.contains("pad.h: length"))
        .unwrap()
        .replace("\\n", "\n");
    let named="forma x\n\naxes\n  size = a | b\n  type = x | y\n\ntheme\n  space.md = 3px\n  gap = space.md\n    when size=b: space.lg\n    when size=b type=y: space.sm\n  pad = calc(gap + space.md)\n";
    let mut cyclic = exact_forma::check(named, &contract_lower::forma_vocab()).unwrap();
    let own = cyclic.tokens[0].name.clone();
    cyclic.tokens[0].names.push(own.clone());
    vector(
        16,
        0,
        fv::base_reads(&cyclic, &own),
        json!(bases_of(&cyclic, &own)),
    );
    let t = &cyclic.design.tokens[1];
    vector(15, 0, fv::branch_loan(t, &[]), json!(branch_of(t, &[], 0)));
    for d in [design.as_str(), named] {
        let f =
            exact_forma::traced(|| exact_forma::check(d, &contract_lower::forma_vocab())).unwrap();
        for token in &f.design.tokens {
            for tuple in 0..f.tuples {
                vector(
                    15,
                    tuple as u64,
                    fv::branch_loan(token, &f.design.axes),
                    json!(branch_of(token, &f.design.axes, tuple)),
                );
            }
        }
        for name in ["missing", "pad.h", "pad", "gap", "pad.b"] {
            vector(16, 0, fv::base_reads(&f, name), json!(bases_of(&f, name)));
            for (i, entry) in bases_by_tuple(&f, name).iter().enumerate() {
                vector(
                    16,
                    0,
                    legacy_reads::base_reads(&f, name, Some(i)),
                    entry["light"].clone(),
                );
            }
        }
    }
}

fn server_vectors() {
    use std::{
        fs,
        io::{BufRead, BufReader, Write},
        process::{Command, Stdio},
    };
    let fixture = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/forma_serve.rs"
    ));
    let pair = fixture
        .split('"')
        .find(|s| s.starts_with("forma t") && s.contains("pair=ground,Canvas"))
        .unwrap()
        .replace("\\n", "\n");
    let vocab = contract_lower::forma_vocab();
    for d in [
        pair.as_str(),
        "forma t\n\ntheme\n  longer = #000  scheme=fixed\n",
    ] {
        let mut f = exact_forma::check(d, &vocab).unwrap();
        f.design.dials = exact_forma::parse("forma t\n\ndials\n  roundness: number = 1 in 0..2\n")
            .unwrap()
            .dials;
        for pass in 0..3 {
            if pass == 1 {
                f.design.tokens[0].meta.extend([
                    ("extra".to_string(), "abc".to_owned()),
                    ("again".into(), "b".into()),
                ]);
                f.tokens[0].pairs = vec!["Absent".into()];
                if f.tokens.len() > 1 {
                    f.tokens[0].name = f.tokens[1].name.clone();
                }
            }
            if pass == 2 {
                f.tokens[0].name = "param.test".into();
            }
            let (meta, pairs) = original_meta(&f, &vocab);
            vector(19, 0, fv::meta_loan(&f), meta);
            vector(24, 0, fv::pair_loan(&f, &vocab), pairs);
        }
    }
    let dir = env::current_dir().unwrap().join("server");
    fs::create_dir_all(&dir).unwrap();
    let design="forma example\n\naxes\n  size = small | large\n\ntheme\n  gap = space.md\n    when size=large: space.lg\n  side = space.sm\n  pad = calc(gap + side)\n  ink = #000000  scheme=fixed\n";
    fs::write(
        dir.join("app.contract"),
        "component App\n  view\n    text \"a\"\n",
    )
    .unwrap();
    fs::write(dir.join("app.forma"), design).unwrap();
    let mut child = Command::new(env::var("FV_CONTRACT").unwrap())
        .env("EXACT_ROOT", env!("RUST_TREE"))
        .args(["forma", "serve", "--stdio"])
        .arg(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut n = 0;
    let mut ask = |mut q: Value| {
        n += 1;
        q["id"] = json!(n);
        writeln!(input, "{q}").unwrap();
        let reply: Value = serde_json::from_str(&output.next().unwrap().unwrap()).unwrap();
        assert_eq!(reply["id"], n);
        reply
    };
    let f = exact_forma::check(design, &contract_lower::forma_vocab()).unwrap();
    let describe = ask(json!({"method":"describe"}));
    vector(
        24,
        0,
        fv::pair_loan(&f, &vocab),
        describe["ok"]["pairs"].clone(),
    );
    vector(19, 0, fv::meta_loan(&f), describe["ok"]["meta"].clone());
    for (t, d) in f.tokens.iter().zip(&f.design.tokens) {
        let reply = ask(json!({"method":"explain","token":t.name}));
        let mut expected = reply["ok"].clone();
        for k in ["bases", "bases_by_tuple"] {
            expected.as_object_mut().unwrap().remove(k);
        }
        let columns = |line| {
            (0..f.tuples)
                .find(|&i| branch_of(d, &f.design.axes, i) == line)
                .and_then(|i| columns_of(&t.values[i].css()))
        };
        vector(
            18,
            0,
            fv::explain_loan(&t.name, t, d, describe["ok"]["files"].clone(), columns),
            expected,
        );
    }
    for (both, asked) in [
        (true, json!([])),
        (true, json!(2)),
        (false, json!([1])),
        (false, json!(null)),
        (false, json!([])),
        (false, json!(vec!["pad"; 4096])),
        (false, json!(vec!["pad"; 4097])),
    ] {
        let mut q = json!({"method":"resolve","tokens":asked});
        if both {
            q["token"] = json!("gap")
        }
        let reply = ask(q);
        assert!(reply["error"].is_object() || reply["ok"].is_object());
        vector(17, 0, fv::admission(both, &asked), reply["error"].clone());
    }
    for bytes in [RESOLVE_BYTES - 1, RESOLVE_BYTES, RESOLVE_BYTES + 1] {
        vector(
            17,
            bytes as u64,
            Loan::default(),
            charge(bytes).unwrap_or_else(|e| e),
        );
    }
    drop(input);
    assert!(child.wait().unwrap().success());
}
fn operations() {
    use exact_forma::Op;
    let mut app = contract::forma_params::AppParams::default();
    app.packages.push(contract_syntax::DesignSource {
        path: "dir/p".into(),
        home: "reading.forma".into(),
        text: "forma reading\n\ntheme\n  reading.pad: length = 4px\n".into(),
        source_id: 0,
        bindable: false,
        package: Some("@acme/reading".into()),
        root: None,
    });
    let file = "app.forma";
    for (restoring, design, rows) in [
        (false, "", ""),
        (false, "", "sreading.pad sreading.pad wreading.pad"),
        (false, "", "wreading.pad"),
        (false, "", "sspace.md"),
        (false, "", "aspace.md"),
        (false, "", "areading.fake"),
        (false, "", "areading"),
        (false, "", "rreading.other"),
        (false, "", "rspace.md"),
        (false, "", "rreading.pad"),
        (false, "", "sreading.pad dreading.pad sreading.pad"),
        (true, "", "areading.pad areading.pad"),
        (true, "", "areading.pad wreading.pad"),
        (
            true,
            "forma a\n\ntheme\n  reading.pad = 3px\n",
            "areading.pad",
        ),
        (false, "", "ospace.md sspace.md rsafe wreading.pad"),
        (false, "", "sreading.pad rsafe sreading.pad"),
        (false, "", "aother rmore sother dmore"),
        (false, "", "xother sreading.pad areading.pad"),
        (false, "", "sreading.pad sspace.md wreading.pad"),
        (
            false,
            "forma t\n\ntheme\n  reading.pad = 2px\n",
            "sspace.md wreading.pad",
        ),
    ] {
        let input: Vec<(String, Op)> = rows
            .split_whitespace()
            .map(|op| {
                let name = op[1..].to_owned();
                let tag = op.as_bytes()[0];
                let item = match tag {
                    b'a' => Op::AddToken {
                        name,
                        kind: None,
                        value: "3px".into(),
                        meta: vec![],
                        whens: vec![],
                        comment: None,
                        before: None,
                    },
                    b'd' => Op::RemoveToken { name },
                    b'r' => Op::RenameToken {
                        from: "reading.pad".into(),
                        to: name,
                    },
                    b'x' => Op::SetDial {
                        name,
                        value: "x".into(),
                    },
                    _ => Op::SetToken {
                        name,
                        when: if tag == b'w' {
                            vec![("size".into(), "lg".into())]
                        } else {
                            vec![]
                        },
                        value: "3px".into(),
                        at: None,
                        comment: Some("example".into()),
                    },
                };
                (
                    (if tag == b'o' { "other.forma" } else { file }).to_owned(),
                    item,
                )
            })
            .collect();
        let mut expected = Vec::new();
        for j in 0..input.len() {
            let mut prefix = input[..=j].to_vec();
            if let Err(error) = packages::ops(&mut prefix, &app, None, file, design, restoring) {
                expected.push(error);
                break;
            }
            if prefix[j] == input[j] {
                expected.push(Value::Null)
            } else if let Op::AddToken { kind, .. } = &prefix[j].1 {
                expected.push(json!({"kind":kind}))
            } else {
                panic!()
            }
        }
        vector(
            20,
            restoring as u64,
            fv::op_loan(&input, &app, file, design),
            json!(expected),
        );
    }
}
fn icon_vectors() {
    use contract_lower::params::ParamToken;
    use contract_syntax::{params::ComponentParam, Span};
    let dir = std::path::Path::new("fixture");
    let design = "app.forma";
    let text="forma t\n\nicons\n  icon.reply = icon(sf \"star\")\n  icon.alias = icon.reply\n  icon.deep = icon.alias\n  icon.next = icon.reply\n";
    let f = exact_forma::check(text, &contract_lower::forma_vocab()).unwrap();
    let mut app = contract::forma_params::AppParams::default();
    let snap = vec![(design.into(), text.into(), "digest".into())];
    for icon in &f.icons {
        for sources in [&snap[..], &[][..]] {
            let loan = fv::icon_loan(
                design,
                &app,
                sources,
                &f,
                icon,
                explain::draws(dir, &app, icon),
                None,
            );
            vector(
                21,
                0,
                loan,
                json!(explain::icon(dir, design, &app, sources, &f, &icon.name)),
            );
        }
    }
    vector(
        22,
        0,
        fv::icons_loan(design, &app, &[], "missing"),
        original_aliases(design, &app, &[], "missing"),
    );
    for (id, name, token, kind, value) in [
        ("a#Card", "glyph", "param.g", "icon", " \"icon.deep\" "),
        ("a#Card", "other", "param.z", "icon", "param.glyph"),
        ("b#X", "plain", "param.p", "color", "icon.reply"),
        ("b#X", "alias", "param.a", "icon", "param.g"),
        ("b#X", "cross", "param.cross", "icon", "param.glyph"),
        ("a#Card", "miss", "param.m", "icon", "glyph"),
        ("c#Card", "glyph", "param.c", "icon", "none"),
    ] {
        let param = ComponentParam {
            name: name.into(),
            kind: kind.into(),
            default: value.into(),
            default_span: Span::at(1, 1, 2, 0),
            attrs: vec![],
            span: Span::at(1, 2, 3, 0),
        };
        app.tokens.push(ParamToken {
            token: token.into(),
            full: format!("{id}.{name}"),
            identity: id.into(),
            param,
            package: None,
            root: None,
        });
        for key in ["icon.reply", "icon.next", "param.g", "missing"] {
            for extra in ["", "\nparams\n  Card.glyph = icon.next\n"] {
                let snap = vec![(design.into(), format!("{text}{extra}"), "".into())];
                vector(
                    22,
                    0,
                    fv::icons_loan(design, &app, &snap, key),
                    original_aliases(design, &app, &snap, key),
                );
            }
        }
    }
    let icon = &f.icons[0];
    app.tokens[0].token = icon.name.clone();
    for default in ["\"param.z\"", "param.z", "icon.alias", "unknown"] {
        app.tokens[0].param.default = default.into();
        let p = &app.tokens[0];
        let d = explain::param(dir, design, p, &app, &snap);
        let loan = fv::icon_loan(
            design,
            &app,
            &snap,
            &f,
            icon,
            explain::draws(dir, &app, icon),
            Some((p, d)),
        );
        vector(
            21,
            0,
            loan,
            json!(explain::icon(dir, design, &app, &snap, &f, &icon.name)),
        );
    }
}

fn shadow_vectors() {
    let input = include_str!(concat!(
        env!("RUST_TREE"),
        "/contract/cli/tests/it/forma_serve_shadow_columns.rs"
    ));
    let fixture = input
        .split("const DESIGN: &str = \"")
        .nth(1)
        .unwrap()
        .split("\";")
        .next()
        .unwrap();
    for design in [fixture,"forma t\n\ntheme\n  dim: text-shadow = 1.75px space.sm\n  clear.shadow: box-shadow = none\n  third: box-shadow = -1px calc(space.md / 3) #fff\n"]{
        let f=exact_forma::check(design,&contract_lower::forma_vocab()).unwrap();
        for token in f.tokens{
            for v in token.values{
                if let exact_forma::Value::Shadow(s)=v{
                    vector(23,0,legacy_reads::shadow_loan(&s.list),json!(shadow_columns_of(&s)));
                    for r in &s.list{
                        vector(23,1,legacy_reads::shadow_loan(std::slice::from_ref(r)),json!(one_shadow_columns(s.text,r)));
                    }
                }
            }
        }
    }
}

fn watch_vectors() {
    let items = vec![
        ("z".to_owned(), Some(vec![1, 2, 3, 4])),
        ("a/é".to_owned(), None),
        ("z".to_owned(), None),
        ("z".to_owned(), Some(vec![0xff, 0, 0, 0, 5])),
        ("a/é".to_owned(), Some(vec![])),
        ("z".to_owned(), Some(vec![1, 2])),
        ("z".to_owned(), Some(vec![1, 2, 3, 4, 0, 5])),
        ("z".to_owned(), Some(vec![1, 2, 3, 4])),
    ];
    for i in 0..=items.len() {
        vector(
            26,
            0,
            fv::asset_loan(&items[..i]),
            json!(asset_reference(items[..i].to_vec())),
        );
    }
    let mut roots = Vec::new();
    for (links, installs) in [
        (vec![], vec![]),
        (vec!["b", "b", "a"], vec!["z", "a", "Z", "b"]),
        (vec!["é", "z"], vec!["", "x", "a", "x"]),
    ] {
        let own = |v: Vec<&str>| v.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let links = own(links);
        let installs = own(installs);
        vector(
            25,
            0,
            fv::watch_loan([&installs, &links, &roots]),
            watch_reference(roots.clone(), links, installs),
        );
        roots = own(vec!["z", "a", "z", "b"]);
    }
}
