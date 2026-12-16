// This extra test is built after running the unmodified suite. The stock
// run records an answer for each call, including private editor clients.
use crate::typescript::{Node, Noted, Table, inline, parameter, record};

struct Checked;
impl Table for Checked {
    type Id = u32;
    fn node<'a>(&'a self, id: &'a u32) -> Option<Node<'a, u32>> {
        Some(match id {
            0 => Node::Record(
                "Post",
                vec![("type", 1), ("author-id", 2), ("author", 2), ("ready", 7)],
            ),
            1 => Node::List(3),
            2 => Node::Record("Author", vec![("name", 4)]),
            3 => Node::Option(5),
            4 => Node::String(vec!["A", "B\u{2028}Q"]),
            5 => Node::Number,
            6 => Node::Record("", vec![("quoted name", 8), ("owner", 0)]),
            7 => Node::Bool,
            8 => Node::Unit,
            9 => Node::List(4),
            11 => Node::Record("", vec![("first", 2), ("missing", 10)]),
            _ => return None,
        })
    }
}
#[test]
fn emit_runtime_calls() {
    let dir = std::path::PathBuf::from(std::env::var_os("EMIT_LIVE").unwrap());
    let mut count: usize = 0;
    // AUDIT
    let path = dir.join("app.contract");
    let design = dir.join("app.forma");
    let src = "type Post = {\n  title: string,\n}\ncomponent App\n  view\n    text \"ok\"\n";
    std::fs::write(&path, src).unwrap();
    let mut p = crate::compile(src).unwrap();
    let names = std::collections::BTreeSet::new();
    compare!("cli_rust+cli_emit_plan_step", crate::rust(&p, &names));
    compare!("cli_rust_json", crate::rust_json(&p, &names));
    let opts = crate::RustOptions::default();
    compare!("cli_emit_defaults", crate::RustOptions::default());
    compare!(
        "cli_rust_with_options",
        crate::rust_with_options(&p, &names, &opts)
    );
    compare!("cli_module_rust", crate::module_rust(&p));
    compare!("cli_typescript", crate::typescript(&p));
    compare!(
        "cli_typescript_exporting",
        crate::typescript_exporting(&p, Some(&[]), &["q".into()])
    );
    compare!(
        "cli_emit_driver+cli_emit_lease+cli_emit_records",
        crate::compile_path_for_rust(&path).map(|(plan, names)| (plan.encode(), names))
    );
    compare!(
        "cli_emit_driver+cli_emit_batch",
        crate::compile_path_for_rust(&dir.join("missing.contract"))
            .err()
            .unwrap()
            .into_iter()
            .map(|e| (e.id.to_string(), e.message))
            .collect::<Vec<_>>()
    );
    compare!("cli_emit_resume", crate::typescript::design_exports_from("forma app\n\nexports\n  accent\n"));
    compare!("cli_emit_resume", crate::design_exports(&path));
    std::fs::write(&design, [255]).unwrap();
    compare!("cli_emit_utf8", crate::design_exports(&path));
    let source = "forma app\n\nexports\n  accent\n  other\n";
    // The provider must observe the supplied sources despite conflicting bytes.
    // OVERLAY
    compare!("cli_emit_overlay+cli_emit_exports", from_overlay());
    {
        // DRIVE
        // The invalid design stops the loader before it can publish units.
        compare!("cli_emit_driver+cli_emit_batch", {
            let errors = from_contract().err().unwrap();
            assert_eq!(errors[0].id, "forma-unreadable");
            errors
        });
        std::fs::remove_file(&design).unwrap();
        compare!("cli_emit_driver+cli_emit_lease+cli_emit_records", {
            let (plan, names) = from_contract().unwrap();
            (plan.encode(), names)
        });
        std::fs::write(&path, src).unwrap();
    }
    std::fs::write(&design, source).unwrap();
    compare!("cli_emit_exports", crate::design_exports(&path));
    compare!(
        "cli_emit_exports",
        crate::typescript::design_exports_from(source)
    );
    compare!(
        "cli_emit_resume",
        crate::typescript::design_exports_from("this is not a design")
    );
    compare!("cli_emit_parameter", parameter("default"));
    compare!("cli_emit_parameter", parameter("abc"));
    compare!("cli_emit_editor", crate::symbols::emit_checked_cases());
    let mut partial = Noted::default();
    compare!(
        "cli_emit_editor",
        (record(&Checked, &11, &mut partial), partial.order.clone())
    );
    assert_eq!(partial.order, vec![2]);
    let mut seen = Noted::default();
    for id in [6, 0, 1, 4, 9, 10] {
        compare!(
            "cli_emit_editor",
            (inline(&Checked, &id, &mut seen), seen.order.clone())
        );
    }
    for id in [0, 2, 6, 1, 10] {
        compare!(
            "cli_emit_editor",
            (record(&Checked, &id, &mut seen), seen.order.clone())
        );
    }
    // Both subprocess tests use this fixture. Run their exact plan through
    // the binding entry and require the included storage text to be intact.
    let case = include_str!("../tests/it/typescript.rs");
    let contract = case
        .split_once("const CONTRACT: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    std::fs::remove_file(&design).unwrap();
    std::fs::write(&path, contract).unwrap();
    let (cli_plan, _) = crate::compile_path_all_unchecked(&path, false).unwrap();
    compare!(
        "cli_typescript_exporting",
        crate::typescript_exporting(&cli_plan, crate::design_exports(&path).as_deref(), &[])
    );
    compare!("cli_emit_alias", crate::typescript(&cli_plan));
    std::fs::write(&path, "not a contract").unwrap();
    compare!("cli_emit_driver+cli_typescript", {
        let (plan, map) = crate::compile_path_source_all(&path, contract, false).unwrap();
        assert!(map.is_none());
        crate::typescript(&plan)
    });
    compare!(
        "cli_emit_driver+cli_emit_batch",
        crate::compile_path_source_all(&path, "not a contract", false)
            .err()
            .unwrap()
    );
    let timer = case
        .split_once("fn unknown_handlers_continue_through_siblings_children_and_timer_targets() {")
        .unwrap()
        .1;
    let literal = timer
        .split_once("let source=")
        .unwrap()
        .1
        .split_once(";\n")
        .unwrap()
        .0;
    let timers = serde_json::from_str::<String>(literal)
        .unwrap()
        .replace("press=saev", "press=save")
        .replace("press=svae", "press=save");
    compare!("cli_emit_driver+cli_emit_batch", {
        let errors =
            crate::compile_path_source_all(std::path::Path::new("app.contract"), &timers, false)
                .err()
                .expect("unknown actions refuse");
        let first = errors.first().unwrap();
        assert_eq!(first.id, "analyze-unknown-action");
        let unknown: Vec<_> = errors
            .iter()
            .filter(|e| e.id == "analyze-unknown-action")
            .collect();
        assert_eq!(unknown.len(), 2);
        assert!(unknown.iter().all(
            |e| e.message.contains("save") || e.related.iter().any(|r| r.note.contains("save"))
        ));
        (first.id.clone(), first.message.clone(), errors)
    });
    std::fs::write(&path, contract).unwrap();
    let dts = crate::typescript(&cli_plan).unwrap();
    assert!(dts.contains(include_str!("../../../data/storage.d.ts")));
    p.types[0].name.0 = u32::MAX;
    compare!("cli_emit_invalid", crate::typescript(&p));
    compare!("cli_emit_invalid", crate::rust(&p, &names));
    let mut checked = 0u32;
    let mut generated = 0u32;
    for first in (0..1_000_000u32).step_by(1000) {
        let end = first + 1000;
        compare!(
            "cli_emit_editor",
            (first..end).map(editor_sample).collect::<Vec<_>>()
        );
        compare!(
            "cli_emit_parameter",
            (first..end)
                .map(|i| (i, parameter(&example(i).key)))
                .collect::<Vec<_>>()
        );
        compare!(
            "cli_emit_resume",
            (first..end).map(design_sample).collect::<Vec<_>>()
        );
        compare!(
            "cli_emit_editor",
            (first..end)
                .map(crate::symbols::emit_checked_sample)
                .collect::<Vec<_>>()
        );
        checked += end - first;
        generated += end - first;
    }
    println!("checked owner cases {checked}");
    println!("generated clients {generated}");
    println!("emit calls {count}");
}

// The symbols table is a callback, not a Plan. Vary its names, nesting,
// quoting, unsupported nodes and first-use order independently of the
// Plan sweep. Keep each group small enough to print the failing input.
struct Example {
    key: String,
    name: String,
    seed: u32,
}
impl Table for Example {
    type Id = u32;
    fn node<'a>(&'a self, id: &'a u32) -> Option<Node<'a, u32>> {
        Some(match *id {
            0 => Node::Record(
                &self.name,
                vec![(&self.key, 1), ("nested", 2), ("again", 2)],
            ),
            1 => Node::List(3),
            2 => Node::Record("Shared", vec![]),
            3 => match self.seed % 8 {
                0 => Node::Number,
                1 => Node::Bool,
                2 => Node::Unit,
                3 => Node::String(vec![&self.key, "other"]),
                4 => Node::Option(2),
                5 => Node::List(2),
                6 => Node::Record("", vec![(&self.key, 2)]),
                _ => return None,
            },
            _ => return None,
        })
    }
}
fn example(i: u32) -> Example {
    let seed = i.wrapping_mul(1664525).wrapping_add(1013904223);
    let parts = [
        "", "ok", "$", "9", "é", "e\u{301}", "a-b", "\0", "\u{2028}", "\u{2029}", "\n", "\"", "\\",
        "case",
    ];
    let start = parts[((seed >> 8) as usize) % parts.len()];
    let name = if seed & 16 != 0 {
        format!("T{seed}")
    } else {
        String::new()
    };
    Example {
        seed,
        name,
        key: format!("{start}{seed}"),
    }
}
fn editor_sample(i: u32) -> (u32, Option<String>, Option<String>, Vec<u32>) {
    let t = example(i);
    let mut found = Noted::default();
    let text = inline(&t, &0, &mut found);
    let body = record(&t, &0, &mut found);
    (i, text, body, found.order)
}
fn design_sample(i: u32) -> (u32, Option<Vec<String>>) {
    let t = example(i);
    let text = match t.seed % 6 {
        0 => format!("forma App\n\nexports\n  accent{}\n  extra\n", t.seed),
        1 => format!("forma App\n\nexports\n  {}\n", t.key),
        2 => format!("forma App\n\ntheme\n  token{} = #112233\n", t.seed),
        3 => format!("forma App\nexports\n  x{}\n  x{}\n", t.seed, t.seed),
        4 => format!("forma App\n//{}\nexports\n", t.seed),
        _ => format!("forma App\nexports\n  x{}\n  invalid #\n", t.seed),
    };
    (i, crate::typescript::design_exports_from(&text))
}
