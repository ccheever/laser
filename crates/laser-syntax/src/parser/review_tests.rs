use super::syntax_tests::roundtrip;
use super::*;

fn parse(source: &str) -> File {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut diagnostics);
    assert!(diagnostics.items.is_empty(), "{source}\n{diagnostics:?}");
    file
}

fn function(item: &Item) -> &FnDecl {
    let ItemKind::Fn(function) = &item.kind else {
        panic!("expected function: {item:?}");
    };
    function
}

fn statements(file: &File) -> &[Stmt] {
    let FnBody::Block(block) = &function(&file.items[0]).body else {
        panic!("expected function body");
    };
    &block.stmts
}

#[test]
fn range_precedence() {
    for op in ["..", "..="] {
        for boolean in ["&&", "||"] {
            let source = format!("const X = a {boolean} b{op}c\nconst Y = a{op}b {boolean} c\n");
            let file = parse(&source);
            for (index, item) in file.items.iter().enumerate() {
                let ItemKind::Const(c) = &item.kind else {
                    panic!()
                };
                let ExprKind::Range { lo, hi, .. } = &c.value.kind else {
                    panic!("range must bind below {boolean}: {:?}", c.value);
                };
                let operand = if index == 0 { lo } else { hi };
                assert!(matches!(operand.kind, ExprKind::Binary { .. }));
            }
            roundtrip(&source);
        }
    }
}

#[test]
fn comparisons_and_ranges_are_non_associative() {
    for ops in [vec!["<", "<=", ">", ">=", "==", "!="], vec!["..", "..="]] {
        for left in &ops {
            for right in &ops {
                let source = format!("const BAD = a {left} b {right} c\nconst GOOD = 1\n");
                let mut diagnostics = Diagnostics::new();
                let (file, _) = parse_file(FileId(0), &source, 0, &mut diagnostics);
                assert_eq!(
                    diagnostics.items.iter().map(|d| d.code).collect::<Vec<_>>(),
                    ["E_UNEXPECTED_TOKEN"],
                    "{source}"
                );
                assert_eq!(file.items.len(), 1);
                assert_eq!(file.items[0].name().unwrap().name, "GOOD");
                roundtrip(&format!(
                    "const X = (a {left} b) {right} c\nconst Y = a {left} (b {right} c)\n"
                ));
            }
        }
    }
    roundtrip("const X = a < b && c < d || e == f\nconst Y = a < b..c < d\n");
}

#[test]
fn recovery_after_an_unclosed_brace() {
    let items = [
        "fn good() { 1 }",
        "pub fn good() {}",
        "async fn good() {}",
        "type Good = i53",
        "enum Good { A }",
        "trait Good {}",
        "impl Good {}",
        "resource Good { fn close(own self) }",
        "const GOOD = 1",
        "import pkg as good",
        "test \"good\" {}",
        "#[derive(Eq)] type Good = i53",
        "value type Good = {}",
        "object type Good = {}",
        "frozen type Good = {}",
    ];
    for good in items {
        let source = format!("fn bad() {{ let x = )\n{good}\nconst BAD = )\nfn last() {{}}\n");
        let mut diagnostics = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), &source, 0, &mut diagnostics);
        assert_eq!(file.items.len(), 2, "{source}\n{diagnostics:?}");
        assert_eq!(file.items[1].name().unwrap().name, "last");
        let unclosed = diagnostics
            .items
            .iter()
            .filter(|d| d.message.contains("unclosed"))
            .collect::<Vec<_>>();
        assert_eq!(unclosed.len(), 1, "{diagnostics:?}");
        assert_eq!(unclosed[0].code, "E_UNEXPECTED_TOKEN");
        assert_eq!(
            &source[unclosed[0].span.start as usize..unclosed[0].span.end as usize],
            "{"
        );
        assert_eq!(diagnostics.error_count(), 3, "{diagnostics:?}");
    }
    let source = "impl Broken {\n  fn bad() { let x = )\n  fn nested() {}\nfn good() {}\n";
    let mut diagnostics = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut diagnostics);
    assert_eq!(file.items.len(), 1);
    assert_eq!(file.items[0].name().unwrap().name, "good");
    assert_eq!(
        diagnostics
            .items
            .iter()
            .filter(|d| d.message.contains("unclosed"))
            .count(),
        1
    );
}

#[test]
fn provide_with_a_record_operand() {
    for value in [
        "C { value: 1 }",
        "a + C { value: 1 }",
        "C { value: 1 }.value",
        "await C { value: 1 }.get()",
        "C { value: 1 } as Cap",
        "f(C { value: 1 })",
        "return C { value: 1 }",
        "break C { value: 1 }",
    ] {
        roundtrip(&format!("fn f() {{ provide ({value}) as cap {{}} }}\n"));
    }
}

#[test]
fn identity_duplicates_after_a_rename() {
    let original = "19c278c97bb3";
    let retry = &laser_core::sha256::sha256_hex(b"module\0fn\0a\x000\x001")[..12];
    for source in [
        format!("#[id(\"{original}\")] fn b() {{}}\nfn a() {{}}"),
        format!("fn a() {{}}\n#[id(\"{original}\")] fn b() {{}}"),
        format!("fn a() {{}}\nimpl B {{ #[id(\"{original}\")] fn b() {{}} }}"),
        format!("fn a() {{}}\ntrait B {{ #[id(\"{original}\")] fn b() }}"),
        format!("fn a() {{}}\nresource B {{ #[id(\"{original}\")] fn close(own self) }}"),
        format!("fn a() {{}}\n#[id(\"{original}\")] fn b() {{}}\n#[id(\"{retry}\")] fn c() {{}}"),
    ] {
        let mut file = parse(&source);
        let mut again = file.clone();
        crate::assign_ids(&mut file, "module");
        assert!(crate::duplicate_ids(&file).is_empty(), "{source}");
        crate::assign_ids(&mut again, "module");
        assert_eq!(file, again);
        assert_eq!(crate::assign_ids(&mut again, "another seed"), 0);
        assert_eq!(file, again);
        assert!(crate::print_file(&file).contains(&format!("#[id(\"{original}\")]")));
        roundtrip(&crate::print_file(&file));
    }
}

#[test]
fn continuation_after_keyword_operators() {
    let source =
        "fn f() {\nlet x = y as\n i64\nawait\n work()?\nreturn\n1\nbreak\n2\ncontinue\n3\n}";
    let file = parse(source);
    let stmts = statements(&file);
    assert_eq!(stmts.len(), 8);
    assert!(matches!(
        &stmts[0].kind,
        StmtKind::Let {
            init: Expr {
                kind: ExprKind::Cast { .. },
                ..
            },
            ..
        }
    ));
    assert!(
        matches!(&stmts[1].kind, StmtKind::Expr(Expr { kind: ExprKind::Try(e), .. }) if matches!(e.kind, ExprKind::Await(_)))
    );
    assert!(matches!(
        &stmts[2].kind,
        StmtKind::Expr(Expr {
            kind: ExprKind::Return(None),
            ..
        })
    ));
    assert!(matches!(
        &stmts[4].kind,
        StmtKind::Expr(Expr {
            kind: ExprKind::Break { value: None, .. },
            ..
        })
    ));
    assert!(matches!(
        &stmts[6].kind,
        StmtKind::Expr(Expr {
            kind: ExprKind::Continue { label: None },
            ..
        })
    ));
    roundtrip(source);
}

#[test]
fn effect_row_binding_on_fn_typed_return_types() {
    let source = "fn f() -> fn() ! {io} {}\nfn g() -> (fn() ! {io}) ! {alloc} {}\n";
    let file = parse(source);
    for (index, item) in file.items.iter().enumerate() {
        let f = function(item);
        let TypeKind::Fn { effects, .. } = &f.ret.as_ref().unwrap().kind else {
            panic!("grouping must not create a tuple");
        };
        assert_eq!(effects.is_some(), index == 1);
        if let Some(effects) = effects {
            assert_eq!(effects.effects[0].name, "io");
        }
        assert_eq!(
            f.effects.as_ref().unwrap().effects[0].name,
            if index == 0 { "io" } else { "alloc" }
        );
    }
    roundtrip(source);
    roundtrip("type F = fn() -> (fn() ! {io}) ! {alloc}\nfn h() -> ([]fn() ! {io}) ! {} {}\n");
    let types = parse("type A = (T)\ntype B = (T,)\ntype C = ()\n");
    let kinds = types
        .items
        .iter()
        .map(|item| {
            let ItemKind::Type(t) = &item.kind else {
                panic!()
            };
            let TypeDef::Alias(t) = &t.def else { panic!() };
            &t.kind
        })
        .collect::<Vec<_>>();
    assert!(matches!(kinds[0], TypeKind::Path(_)));
    assert!(matches!(kinds[1], TypeKind::Tuple(ts) if ts.len() == 1));
    assert!(matches!(kinds[2], TypeKind::Tuple(ts) if ts.is_empty()));
}

#[test]
fn refinements_inside_type_arguments() {
    for (operator, expected) in [(">", BinOp::Gt), (">=", BinOp::Ge), (">>", BinOp::Shr)] {
        let source = format!("type A = List<T where self {operator} 0>\n");
        let file = parse(&source);
        let ItemKind::Type(t) = &file.items[0].kind else {
            panic!()
        };
        let TypeDef::Alias(Type {
            kind: TypeKind::Path(p),
            ..
        }) = &t.def
        else {
            panic!()
        };
        let TypeKind::Refined { pred, .. } = &p.segments[0].args[0].kind else {
            panic!()
        };
        assert!(matches!(pred.kind, ExprKind::Binary { op, .. } if op == expected));
        roundtrip(&source);
    }
    roundtrip(
        "type A = List<List<T where self > 0>>\ntype B = Map<T where self >= 0, U>\nfn f(x: List<T where self > 0>) {}\nfn g() -> List<T where self >= 0> {}\n",
    );
    roundtrip(
        "type A = List<T where self > 0> where self != 0\nfn f() { let x: List<T where self > 0> = xs }\n",
    );
}

#[test]
fn parenthesized_pattern_is_grouping() {
    let source =
        "fn f() {\nlet (a) = 1\nlet (b,) = (1,)\nlet () = ()\nmatch x { (Some(y)) => y }\n}";
    let file = parse(source);
    let stmts = statements(&file);
    assert!(matches!(
        &stmts[0].kind,
        StmtKind::Let {
            pat: Pattern {
                kind: PatternKind::Binding { .. },
                ..
            },
            ..
        }
    ));
    assert!(
        matches!(&stmts[1].kind, StmtKind::Let { pat: Pattern { kind: PatternKind::Tuple(ps), .. }, .. } if ps.len() == 1)
    );
    assert!(
        matches!(&stmts[2].kind, StmtKind::Let { pat: Pattern { kind: PatternKind::Tuple(ps), .. }, .. } if ps.is_empty())
    );
    assert!(
        matches!(&stmts[3].kind, StmtKind::Expr(Expr { kind: ExprKind::Match { arms, .. }, .. }) if matches!(arms[0].pat.kind, PatternKind::TupleStruct { .. }))
    );
    assert!(crate::print_file(&file).contains("let a = 1"));
    roundtrip(source);
}

#[test]
fn profile_position_before_item_attributes() {
    let source = "#[derive(Eq)]\n#[profile(systems)]\ntype T = {}\n";
    let mut diagnostics = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut diagnostics);
    assert_eq!(
        diagnostics.items.iter().map(|d| d.code).collect::<Vec<_>>(),
        ["E_PROFILE_NOT_FIRST"]
    );
    assert!(file.profile.is_none());
    assert_eq!(file.items.len(), 1);
    roundtrip("#[profile(systems)]\n#[derive(Eq)]\ntype T = {}\n");
}
