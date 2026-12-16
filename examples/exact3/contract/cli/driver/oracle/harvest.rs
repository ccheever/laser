use contract::CompileError;
use std::fmt::Write;

fn hex(text: &str) -> String {
    let mut output = String::new();
    for b in text.bytes() {
        write!(output, "{b:02x}").unwrap();
    }
    output
}

fn warning(e: &CompileError, said: &str, n: usize) {
    println!(
        "W\t{}\t{}\t{}\t{n}\t{}\t{}\t{}\t{}\t{}",
        hex(&e.id),
        hex(&e.message),
        hex(said),
        contract::warning_rank(e),
        contract::web_only(e),
        contract::information(e),
        contract::web_only_said(said),
        hex(&contract::web_only_line(said, n))
    );
}

fn main() {
    fixtures();
    shapes();
    frame();
    display();
    unresolved();
    snapshot(&std::fs::read_to_string("swap.contract").unwrap());
    snapshot("component App\n  view\n    text \"ok\"\n");
    let path = std::env::current_dir().unwrap().join("icons/app.contract");
    let (plan, warnings) = contract::compile_path_all_warned(&path, false);
    plan.unwrap();
    let count = warnings.iter().filter(|e| contract::web_only(e)).count();
    assert!(count > 0);
    for mut e in warnings {
        e.file = Some(std::path::Path::new("app.contract").into());
        warning(&e, &e.to_string(), count);
    }
    let mut seed = 31u32;
    for (i, id) in [
        "lower-symbol-platform",
        "style-undrawn",
        "forma-unreachable",
        "",
        "lower-symbol-alias",
        "lower-header-unplaced",
        "lower-symbol-platform",
        "lower-symbol-platform",
    ]
    .iter()
    .enumerate()
    {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let msg = if i == 6 {
            "x ships web (v), where it is blank"
        } else {
            "x blank on web too"
        };
        let e = CompileError {
            pass: "warning",
            id: id.to_string(),
            message: msg.into(),
            file: None,
            span: Default::default(),
            related: Box::new([]),
        };
        let said = match i {
            1 => String::new(),
            2 => "prefix warning [unclosed".into(),
            3 => "警告 warning [] z".into(),
            4 => " warning [lower-symbol-platform] ".into(),
            0 => " warning [lower-symbol-platform] x blank on web too".into(),
            7 => format!("x warning [a] {e}"),
            _ => format!("Ω:{seed} {e}"),
        };
        warning(
            &e,
            &said,
            [0, 1, usize::MAX, 10, 1, seed as usize, 1, 999][i],
        );
    }
    trap();
}

fn snapshot(src: &str) {
    for path in [false, true] {
        let (plan, notes) = if path {
            contract::testing::compile_snapshot_at(src, std::path::Path::new("icons/app.contract"))
        } else {
            contract::testing::compile_snapshot(src)
        };
        let errors = contract_syntax::parse(src).unwrap();
        let checked =
            contract_types::check_all(&errors, false, contract_lower::tags::style, None).unwrap();
        let stale = contract_analyze::read_after_assign(&checked);
        let failures = contract_analyze::check_all(&checked)
            .err()
            .unwrap_or_default();
        println!(
            "S\t{path}\t{}\t{}\t{}\t{}\t{}",
            stale.iter().map(|e| e.id).collect::<Vec<_>>().join(","),
            failures.iter().map(|e| e.id).collect::<Vec<_>>().join(","),
            notes
                .iter()
                .map(|e| format!("{}:{}", e.pass, e.id))
                .collect::<Vec<_>>()
                .join(","),
            plan.as_ref().err().map_or("", |e| &e.id),
            plan.as_ref()
                .map(|p| contract::plan_digest(&p.encode()))
                .unwrap_or_default()
        );
    }
}

#[path = "adapter/steps.rs"]
mod steps;

fn numbers(values: &[u32]) -> String {
    values
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn fixtures() {
    for src in [
        "",
        "component App\n  state n = 0\n",
        "component App(name: string):\n  view\n    text name\n",
        "component A(n: number, x: string):\n  view\n    text x\ncomponent B\n  state x = 0\n",
    ] {
        let file = contract_syntax::parse(src).unwrap();
        let mut ends = vec![];
        let mut text = String::new();
        let mut name = "";
        if let Some(root) = file.components.first() {
            name = &root.name;
            for p in &root.props {
                text.push_str(&p.name);
                ends.push(text.len() as u32);
            }
        }
        let (tag, answer) = match contract::standalone_root(src) {
            Ok(None) => (0, String::new()),
            Ok(Some(n)) => (1, n),
            Err(e) => {
                assert_eq!(e.id, "analyze-root-props");
                (2, e.message)
            }
        };
        println!(
            "R\t{}\t{}\t{}\t{}\t{tag}\t{}",
            file.components.len(),
            hex(name),
            hex(&text),
            numbers(&ends),
            if answer.is_empty() {
                "-".to_owned()
            } else {
                hex(&answer)
            }
        );
    }
    for path in std::fs::read_dir("scripts")
        .unwrap()
        .map(Result::unwrap)
        .map(|p| p.path())
        .collect::<std::collections::BTreeSet<_>>()
    {
        let src = std::fs::read_to_string(path).unwrap();
        let file = contract_syntax::parse(&src).unwrap();
        let tests = contract::tests(&src).unwrap();
        for (test, expected) in file.tests.iter().zip(tests) {
            let input = file.launch.iter().chain(&test.steps).collect::<Vec<_>>();
            let mut text = vec![];
            let mut rows = vec![];
            for s in &input {
                steps::push(s, &mut text, &mut rows);
            }
            let order = expected
                .steps
                .iter()
                .map(|s| input.iter().position(|t| *t == s).unwrap() as u32)
                .collect::<Vec<_>>();
            println!(
                "L\t{}\t{}\t{}\t{}",
                hex(std::str::from_utf8(&text).unwrap()),
                numbers(&rows),
                file.launch.len(),
                numbers(&order)
            );
        }
    }
    for src in [
        std::fs::read_to_string("example.contract").unwrap(),
        "always \"p\"\n  writes none\n".into(),
        String::new(),
    ] {
        let parsed = contract_syntax::parse(&src);
        let got = contract::properties(&src);
        let n = parsed.as_ref().map_or(0, |f| f.properties.len());
        let v = got.map(|p| p.len() as u32).unwrap_or(u32::MAX);
        println!("P\t{}\t{n}\t{v}", parsed.is_ok());
    }
}

fn unresolved() {
    for names in ["Card", "Card, Row"] {
        let src =
            format!("use {names} from \"./ui.contract\"\ncomponent App\n  view\n    Card()\n");
        let file = contract_syntax::parse(&src).unwrap();
        let item = &file.uses[0];
        let mut names = String::new();
        let mut ends = vec![];
        for n in &item.names {
            names.push_str(&n.name);
            ends.push(names.len() as u32);
        }
        let e = contract::compile(&src).unwrap_err();
        assert_eq!(e.id, "contract-use-unresolved");
        println!(
            "U\t{}\t{}\t{}\t{}",
            hex(&names),
            numbers(&ends),
            hex(&item.path),
            hex(&e.message)
        );
    }
}

#[path = "../../bake/oracle/adapter/plan.rs"]
mod pack;

fn shapes() {
    for (family, valid) in [
        ("exactMIDI", "state: string"),
        ("exactActivities", "linked: bool"),
        ("exactDelivery", "stream: string"),
        ("exactViewport", "width: number"),
        ("exactPage", "name: string"),
        ("exactTransport", "state: string"),
    ] {
        let mut fields = vec!["", "noSuch: number", valid];
        if family == "exactMIDI" {
            fields.push("inputs: number");
        }
        if family == "exactActivities" {
            fields.push("activities: number");
        }
        for field in fields {
            let (def, ty) = if field.is_empty() {
                (String::new(), "number")
            } else {
                (format!("type Facts = {{\n  {field},\n}}\n"), "Facts")
            };
            let src = format!(
                "{def}component App:\n  resource sample = {family}() as shape {ty}\n  view:\n    text \"x\"\n"
            );
            let mut builder = exact_plan::builder::PlanBuilder::from_plan(
                contract::compile(&src.replace(family, "fixture")).unwrap(),
            );
            let source = builder.str(family);
            let mut p = builder.finish().unwrap();
            p.resources[0].source = source;
            emit_shape(&p);
        }
    }
}
fn emit_shape(p: &exact_plan::Plan) {
    let a = pack::pack(p);
    let mut text = String::new();
    for b in a {
        write!(text, "{b:02x}").unwrap();
    }
    let expected = match contract::check(p) {
        Err(contract::BakeError::Lint { id, message, .. }) if id.ends_with("-field") => {
            hex(&format!("{id}\0{message}"))
        }
        Ok(()) => "-".to_owned(),
        other => panic!("{other:?}"),
    };
    println!("F\t{text}\t{expected}");
}

struct Answer(bool);
impl contract::DataSource for Answer {
    fn ready(&self) -> bool {
        self.0
    }
    fn query(
        &mut self,
        _: &str,
        _: &[exact_plan::Value],
    ) -> Result<exact_plan::Value, exact_data_seam::DataError> {
        Ok(exact_plan::Value::str("ok"))
    }
}

fn frame() {
    let src =
        "component App:\n  resource sample = fixture() as shape string\n  view:\n    text \"x\"\n";
    let plan = contract::compile(src).unwrap();
    for ready in [true, false] {
        let baked = contract::bake(plan.clone(), Answer(ready)).unwrap();
        let r = &baked.resources[0];
        assert_eq!(r.initial.len != 0, r.initial_args.len != 0);
        println!(
            "B\t{ready}\t{}\t{}",
            r.initial.len != 0,
            contract::plan_digest(&baked.encode())
        );
    }
}

#[path = "adapter/display_rows.rs"]
mod display_rows;
fn display() {
    use contract_syntax::Span;
    use std::os::unix::ffi::OsStrExt;
    let mut set = vec![];
    let mut batch = display_rows::Rows::new();
    assert!(contract::format_compile_errors(&set).is_empty());
    println!("D\t\t\t-");
    for (i, raw) in [
        None,
        Some(&b"dir/\xff\xe1\x80b\xf0\x90"[..]),
        Some(&b""[..]),
        Some(&b"path"[..]),
    ]
    .iter()
    .enumerate()
    {
        let e = CompileError {
            pass: if i % 2 == 1 { "warning" } else { "syntax" },
            id: format!("err-{i}"),
            span: Span::at(i as u32, u32::MAX, 0, 0),
            file: raw.map(|b| std::path::Path::new(std::ffi::OsStr::from_bytes(b)).into()),
            related: vec![
                contract::RelatedLocation {
                    span: Span::default(),
                    file: Some("δ".into()),
                    note: "first".into(),
                },
                contract::RelatedLocation {
                    span: Span::at(3, 10, 12, 0),
                    file: None,
                    note: String::new(),
                },
            ]
            .into(),
            message: "δ\n\"".into(),
        };
        batch.push(
            e.is_warning() as u32,
            &e.span,
            e.file.as_deref(),
            &e.id,
            &e.message,
        );
        for r in e.related.iter() {
            batch.push(2, &r.span, r.file.as_deref(), "", &r.note);
        }
        set.push(e);
        let mut text = String::new();
        for b in &batch.text {
            write!(text, "{b:02x}").unwrap();
        }
        println!(
            "D\t{text}\t{}\t{}",
            batch
                .rows
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(","),
            hex(&contract::format_compile_errors(&set))
        );
    }
}

// tests/it/lists.rs, callback_runs_are_bounded_per_evaluation_and_the_trap_is_named.
fn trap() {
    struct Xs;
    impl contract::DataSource for Xs {
        fn query(
            &mut self,
            _: &str,
            _: &[exact_plan::Value],
        ) -> Result<exact_plan::Value, exact_data_seam::DataError> {
            Ok(exact_plan::Value::list(vec![
                exact_plan::Value::Number(1.0);
                256
            ]))
        }
    }
    let src = r#"component A
  resource xs = xs() as shape number[]
  view
    text xs.map(x => xs.map(y => y).length).length.toString() testId="n"
"#;
    let error = contract::bake(contract::compile(src).unwrap(), Xs).unwrap_err();
    let contract::BakeError::Lint { id, message, site } = error else {
        panic!("{error:?}")
    };
    assert_eq!(id, "bake-binding-trap");
    assert!(message.contains("IterationLimit"));
    println!(
        "T\t{}\t{}",
        hex(&message),
        site.map_or(1, |id| id.0 as u64 + 2)
    );
}
