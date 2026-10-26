use super::*;
use laser_core::{FileId, diag::Diagnostics};

fn checked(sources: &[String]) -> (Vec<File>, Tables) {
    let mut diags = Diagnostics::new();
    let mut files = vec![];
    let mut next = 0;
    for (i, text) in sources.iter().enumerate() {
        let (file, id) = laser_syntax::parse_file(FileId(i as u32), text, next, &mut diags);
        next = id;
        files.push(file);
    }
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "{:?}", diags.items);
    (files, tables)
}

#[test]
fn append_receiver_kinds_reuse_storage_without_cloning() {
    use ir::{Builtin, ExprKind, Hold, Proj, Stmt};
    let source = include_str!("../../../tests/native/append_places.lsr");
    let (files, tables) = checked(&[source.to_string()]);
    let program = lower(&files, &tables).unwrap();
    for (name, hold, projection, operands) in [
        ("grow_local", Hold::Owned, "local", 2),
        ("add", Hold::MutRef, "local", 3),
        ("grow_text", Hold::MutRef, "field", 2),
        ("grow_element", Hold::MutRef, "constant index", 2),
        ("grow_index", Hold::MutRef, "variable index", 2),
        ("grow_writer", Hold::Ref, "field", 2),
    ] {
        let function = program.functions.iter().find(|f| f.name == name).unwrap();
        let (target, value) = function
            .body
            .stmts
            .iter()
            .find_map(|stmt| match stmt {
                Stmt::Assign(target, value, _) => Some((target, value)),
                _ => None,
            })
            .unwrap();
        let ExprKind::Builtin(Builtin::StrAppendPlace, args) = &value.kind else {
            panic!("{name} must reuse storage, got {value:?}");
        };
        let ExprKind::BorrowMut(place) = &args[0].kind else {
            panic!("{name}: {args:?}")
        };
        if name == "grow_writer" {
            // The checked store retains a handle to the same cell before RHS
            // evaluation; append still borrows the original field in that cell.
            assert!(function.body.stmts.iter().any(|stmt| matches!(stmt,
                Stmt::Let(ir::Pat::Bind(local), ir::Expr { kind: ExprKind::Read(handle, ir::Use::Clone), .. })
                    if *local == target.root && handle.root == place.root && handle.proj.is_empty())));
        } else {
            assert_eq!(place.root, target.root, "{name}");
        }
        assert_eq!(function.locals[place.root].hold, hold, "{name}");
        assert_eq!(args.len(), operands, "{name}");
        assert!(
            match (projection, place.proj.as_slice()) {
                ("local", []) | ("field", [Proj::TupleField(0)]) => true,
                ("constant index", [Proj::Index(e)]) => matches!(e.kind, ExprKind::Int(0)),
                ("variable index", [Proj::Index(e)]) =>
                    matches!(e.kind, ExprKind::Read(_, ir::Use::Copy)),
                _ => false,
            },
            "{name}: {place:?}"
        );
        if name == "grow_writer" {
            assert!(matches!(&args[1].kind, ExprKind::BorrowTemp(value)
                if matches!(&value.kind, ExprKind::Str(s) if s == "abcdefghijklmnopqrst")));
        }
    }
}

#[test]
fn byte_push_and_each_extend_source_keep_the_leaf_fast_paths() {
    use ir::{Builtin, ExprKind};
    let source = include_str!("../../../tests/native/byte_collections.lsr");
    let (files, tables) = checked(&[source.to_string()]);
    let program = lower(&files, &tables).unwrap();
    for name in [
        "extend_literal",
        "extend_clone",
        "extend_bytes",
        "push_byte",
    ] {
        let function = program.functions.iter().find(|f| f.name == name).unwrap();
        let tail = function.body.tail.as_ref().unwrap();
        let ExprKind::Builtin(op, args) = &tail.kind else {
            panic!("{name}: {tail:?}")
        };
        assert_eq!(
            *op,
            if name == "push_byte" {
                Builtin::ListPush
            } else {
                Builtin::ByteExtend
            },
            "{name}"
        );
        assert!(matches!(args[0].kind, ExprKind::BorrowMut(_)), "{name}");
        assert!(
            match name {
                "extend_literal" | "extend_bytes" =>
                    matches!(&args[1].kind, ExprKind::BorrowTemp(e)
                if matches!(e.kind, ExprKind::Bytes(_))),
                "extend_clone" => matches!(args[1].kind, ExprKind::Borrow(_)),
                _ => true,
            },
            "{name}: {args:?}"
        );
    }
}

#[test]
fn growing_field_allocations_are_bounded_and_push_skips_unneeded_growth() {
    let source = include_str!("../../../tests/native/append_places.lsr");
    let (files, tables) = checked(&[source.to_string()]);
    let program = lower(&files, &tables).unwrap();
    let index = program
        .tests
        .iter()
        .position(|t| t.name == "growing object field")
        .unwrap();
    let mut source = emit_c::emit(&program, false).replace(
        "int main(int argc, char **argv)",
        "int fixture_main(int argc, char **argv)",
    );
    source.push_str(&format!(
        r#"
int main(void) {{
    lsr_tests[{index}]();
    fprintf(stderr, "append allocations=%llu\n", (unsigned long long)lsr_alloc_count);
    if (lsr_alloc_count >= 64) return 1;
    lsr_buf b = {{0}};
    push_buf(&b, 0);
    lsr_alloc_count = lsr_grow_calls = 0;
    for (uint8_t i = 1; i < 4; i++) push_buf(&b, i);
    if (lsr_grow_calls || lsr_alloc_count) return 2;
    push_buf(&b, 4);
    if (lsr_grow_calls != 1 || lsr_alloc_count != 1 || b.len != 5) return 3;
    for (uint8_t i = 0; i < 5; i++) if (b.ptr[i] != i) return 4;
    drop_buf(&b);
    return 0;
}}
"#
    ));
    let dir = scratch("append-allocation-bound");
    let path = dir.join("counted.c");
    let binary = dir.join("counted");
    std::fs::write(&path, source).unwrap();
    let output = Command::new("cc")
        .args([
            "-std=c11",
            "-O2",
            "-ffp-contract=off",
            "-DLSR_COUNT_ALLOC",
            "-w",
        ])
        .arg(&path)
        .arg("-lm")
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = Command::new(binary).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn constant_dependencies_are_reachable_from_main_in_both_emitters() {
    let source = include_str!("../../../tests/native/constant_values.lsr");
    let (files, tables) = checked(&[source.to_string()]);
    for emitter in [Emitter::C, Emitter::Rust] {
        let dir = scratch(&format!("constant-main-{}", emitter.name()));
        let built = match build(&files, &tables, emitter, Mode::Main, &dir) {
            Ok(built) => built,
            Err(BuildError::Unsupported(u)) => panic!("unsupported: {u:?}"),
            Err(BuildError::Toolchain(t)) => panic!("{t}"),
        };
        let output = Command::new(built.binary).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, "hé\0long constant string".as_bytes());
    }
}

fn example(name: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect()
}

fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("laser-native-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn outcomes(sources: &[String], emitter: Emitter, label: &str) -> Vec<(String, String)> {
    let (files, tables) = checked(sources);
    let dir = scratch(label);
    let built = match build(&files, &tables, emitter, Mode::Tests, &dir) {
        Ok(b) => b,
        Err(BuildError::Unsupported(u)) => panic!("unsupported: {u:?}"),
        Err(BuildError::Toolchain(t)) => panic!("{t}"),
    };
    if emitter == Emitter::C
        && sources
            .iter()
            .any(|s| s.contains("view") || s.contains("[]"))
    {
        assert_c_sanitizers(&built, &dir);
    }
    (0..built.tests.len())
        .map(|i| {
            let o = run_test(&built.binary, i);
            (built.tests[i].clone(), format!("{} {:?}", o.status, o.code))
        })
        .collect()
}

#[test]
fn key_encoder_tests_pass_natively_through_rust() {
    for (name, outcome) in outcomes(&example("key_encoder"), Emitter::Rust, "ke-rust") {
        assert_eq!(outcome, "passed None", "{name}");
    }
}

#[test]
fn key_encoder_tests_pass_natively_through_c() {
    for (name, outcome) in outcomes(&example("key_encoder"), Emitter::C, "ke-c") {
        assert_eq!(outcome, "passed None", "{name}");
    }
}

// Sanitizers must preserve both successful tests and intentional Pilot traps.
// Each sanitizer gets its own binary and aborts on the first runtime error.
fn assert_c_sanitizers(built: &Built, dir: &Path) {
    for sanitizer in ["address", "undefined"] {
        let sanitized = dir.join(format!("tests-{sanitizer}"));
        let output = Command::new("cc")
            .args([
                "-std=c11",
                "-O1",
                "-ffp-contract=off",
                "-g",
                "-w",
                &format!("-fsanitize={sanitizer}"),
                "-fno-sanitize-recover=all",
                "-fno-omit-frame-pointer",
            ])
            .arg(&built.source)
            .arg("-lm")
            .arg("-o")
            .arg(&sanitized)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        for (i, name) in built.tests.iter().enumerate() {
            let expected = run_test(&built.binary, i);
            let got = run_test(&sanitized, i);
            assert_eq!(
                (got.status, got.code),
                (expected.status, expected.code),
                "{}: {name} under {sanitizer}: {:?}",
                built.source.display(),
                got.message
            );
        }
    }
}

#[test]
fn c_view_fixtures_agree_under_address_and_undefined_sanitizers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests");
    let mut paths: Vec<_> = std::fs::read_dir(root.join("native"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
        .collect();
    for fixture in [
        "list_slice",
        "list_slice_bounds",
        "list_slice_order",
        "string_views",
    ] {
        paths.push(root.join(format!("conformance/collections/{fixture}.lsr")));
    }
    paths.sort();
    for path in paths {
        let source = std::fs::read_to_string(&path).unwrap();
        if source.contains("// Native: E_UNSUPPORTED")
            || !(source.contains("view")
                || source.contains("[]")
                || source.contains(".strip_prefix(")
                || source.contains(".strip_suffix(")
                || source.contains(".slice(")
                || path.file_stem().is_some_and(|s| {
                    matches!(
                        s.to_str(),
                        Some(
                            "borrow_fields"
                                | "match_temporary"
                                | "utf8_transfer"
                                | "match_own"
                                | "match_guards"
                                | "templates"
                                | "match_record_alloc"
                                | "template_alloc"
                                | "template_places"
                                | "append_places"
                                | "byte_collections"
                                | "constant_values"
                                | "handle_rebind"
                                | "handle_assignment"
                                | "collection_mutation_traps"
                                | "string_iteration_effects"
                        )
                    )
                }))
        {
            continue;
        }
        let (files, tables) = checked(&[source]);
        let dir = scratch(&format!(
            "sanitized-{}",
            path.file_stem().unwrap().to_string_lossy()
        ));
        let built = match build(&files, &tables, Emitter::C, Mode::Tests, &dir) {
            Ok(b) => b,
            Err(BuildError::Unsupported(u)) => panic!("{}: {u:?}", path.display()),
            Err(BuildError::Toolchain(t)) => panic!("{t}"),
        };
        assert_c_sanitizers(&built, &dir);
    }
}

#[test]
fn c_float_try_from_checks_before_casting_under_sanitizers() {
    let source = include_str!("../../../tests/conformance/numeric/try_from_float.lsr");
    let (files, tables) = checked(&[source.to_string()]);
    let dir = scratch("float-try-from");
    let built = match build(&files, &tables, Emitter::C, Mode::Tests, &dir) {
        Ok(built) => built,
        Err(BuildError::Unsupported(items)) => panic!("unsupported: {items:?}"),
        Err(BuildError::Toolchain(message)) => panic!("{message}"),
    };
    for i in 0..built.tests.len() {
        assert_eq!(
            run_test(&built.binary, i).status,
            "passed",
            "{}",
            built.tests[i]
        );
    }
    assert_c_sanitizers(&built, &dir);
}

#[test]
fn c_emitter_pins_inline_string_views_across_reallocation() {
    use ir::{Block, Builtin, Expr, ExprKind, Hold, Local, Place, Stmt, Ty};
    use laser_sema::types::IntKind;
    let source = include_str!("../../../tests/native/string_view_inline.lsr");
    let (files, tables) = checked(&[source.to_string()]);
    let mut program = lower(&files, &tables).unwrap();
    // Public lowering refuses list growth across a string loan because Rust
    // cannot borrow it. Exercise C's independent storage guarantee at the IR
    // boundary, with the same producers and reads as the refusal fixtures.
    for test in &mut program.tests {
        let root = test
            .locals
            .iter()
            .position(|local| local.name == "ss")
            .unwrap();
        let list_ty = test.locals[root].ty.clone();
        let counter = test.locals.len();
        let int_ty = Ty::Int(IntKind::I53);
        test.locals.push(Local {
            name: "i".into(),
            ty: int_ty.clone(),
            hold: Hold::Owned,
        });
        let push = Expr {
            ty: Ty::Unit,
            kind: ExprKind::Builtin(
                Builtin::ListPush,
                vec![
                    Expr {
                        ty: list_ty.clone(),
                        kind: ExprKind::BorrowMut(Place {
                            root,
                            proj: vec![],
                            ty: list_ty,
                        }),
                    },
                    Expr {
                        ty: Ty::Str,
                        kind: ExprKind::Str("zz".into()),
                    },
                ],
            ),
        };
        let growth = Expr {
            ty: Ty::Unit,
            kind: ExprKind::ForRange(
                None,
                counter,
                Box::new(Expr {
                    ty: int_ty.clone(),
                    kind: ExprKind::Int(0),
                }),
                Box::new(Expr {
                    ty: int_ty,
                    kind: ExprKind::Int(100),
                }),
                false,
                Block {
                    stmts: vec![Stmt::Expr(push)],
                    tail: None,
                },
            ),
        };
        let before_reads = test
            .body
            .stmts
            .iter()
            .position(|s| matches!(s, Stmt::Assert(_)))
            .unwrap();
        test.body.stmts.insert(before_reads, Stmt::Expr(growth));
    }
    let dir = scratch("inline-view-reallocation");
    let source = dir.join("tests.c");
    std::fs::write(&source, emit_c::emit(&program, false)).unwrap();
    let binary = dir.join("tests-c");
    let output = Command::new("cc")
        .args(["-std=c11", "-O2", "-ffp-contract=off", "-g", "-w"])
        .arg(&source)
        .arg("-lm")
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let built = Built {
        binary,
        source,
        tests: program.tests.iter().map(|t| t.name.clone()).collect(),
        test_defs: program.tests.iter().map(|t| t.def).collect(),
        phases: vec![],
    };
    for i in 0..built.tests.len() {
        assert_eq!(run_test(&built.binary, i).status, "passed");
    }
    assert_c_sanitizers(&built, &dir);
}

const FAULTS: &str = r#"
fn add(a: i53, b: i53) -> i53 { a + b }
fn second(xs: []u8) -> u8 { xs[1] }
test "passes" { assert add(1, 2) == 3 }
test "fails" { assert add(1, 2) == 4 }
test "i53 overflow" { let big: i53 = 9007199254740991
    assert add(big, 1) > 0 }
test "index" { let xs: List<u8> = [1]
    assert second(xs) == 0 }
test "u8 overflow" { let a: u8 = 200
    assert a + a > 0 }
test "divide" { let z: i64 = 0
    assert 1 / z == 0 }
test "shift" { let n: i64 = 1
    let s: i64 = 64
    assert n << s == 0 }
"#;

// Failures and traps must report the codes Pilot reports.
#[test]
fn faults_report_pilot_codes_under_both_emitters() {
    let expected = [
        ("passes", "passed None"),
        ("fails", "failed Some(\"E_ASSERT_FAILED\")"),
        ("i53 overflow", "trap Some(\"E_OVERFLOW\")"),
        ("index", "trap Some(\"E_INDEX_OUT_OF_RANGE\")"),
        ("u8 overflow", "trap Some(\"E_OVERFLOW\")"),
        ("divide", "trap Some(\"E_DIVIDE_BY_ZERO\")"),
        ("shift", "trap Some(\"E_OVERFLOW\")"),
    ];
    for emitter in [Emitter::C, Emitter::Rust] {
        let got = outcomes(
            &[FAULTS.to_string()],
            emitter,
            &format!("faults-{}", emitter.name()),
        );
        let got: Vec<_> = got.iter().map(|(n, o)| (n.as_str(), o.as_str())).collect();
        assert_eq!(got, expected, "{}", emitter.name());
    }
}

#[test]
fn native_reads_borrow_stable_values_and_consume_owned_payloads() {
    let source = r#"
enum Tree { Leaf(string), Branch(List<Node>) }
value type Node = { kind: Tree, label: string }
object type Cursor = { tokens: List<u8>, pos: size }
fn cursor_len(c: Cursor) -> size { c.tokens.len() }
fn inspect(node: Node) -> string {
    match node.kind {
        Tree.Leaf(text) => node.label.concat(text),
        Tree.Branch(xs) => node.label,
    }
}
fn transfer(own tree: Tree) -> Tree {
    match tree {
        Tree.Leaf(text) => Tree.Leaf(text),
        Tree.Branch(xs) => Tree.Branch(xs),
    }
}
fn bytes_at_end() -> bytes {
    let mut out: List<u8> = []
    out.push(97)
    bytes.from_list(out)
}
test "borrowed match may read another field" {
    let node = Node { kind: Tree.Leaf("leaf"), label: "label" }
    assert inspect(node) == "labelleaf"
    assert inspect(node) == "labelleaf"
}
test "owned recursive payload survives extend and match" {
    let mut xs: List<Node> = []
    xs.extend([Node { kind: Tree.Leaf("x"), label: "y" }])
    let result = transfer(Tree.Branch(xs))
    match result {
        Tree.Branch(nodes) => { assert inspect(nodes[0]) == "yx" },
        _ => { assert false },
    }
}
test "literal copies and mutable byte conversions are independent" {
    let original = "\0hé"
    let copied = original
    let bytes = original.bytes()
    let mut xs = bytes.to_list()
    xs[0] = 120
    xs.push(33)
    assert original == "\0hé"
    assert copied == original
    assert bytes == original.bytes()
    assert xs[0] == 120 as u8
    let empty = "".bytes().to_list()
    assert empty.len() == 0 as size
}
test "decimal formatting keeps integer limits and exact float integers" {
    let minimum: i64 = -9223372036854775808
    let maximum: u64 = 18446744073709551615
    assert minimum.to_string() == "-9223372036854775808"
    assert maximum.to_string() == "18446744073709551615"
    assert 0.to_string() == "0"
    assert 9007199254740991.0.to_string() == "9007199254740991"
    assert (-9007199254740991.0).to_string() == "-9007199254740991"
    assert 9007199254740992.0.to_string() == "9007199254740992"
    assert (-0.0).to_string() == "-0"
}
test "byte conversion snapshots survive later writes and repeated reads" {
    let mut xs: List<u8> = [97]
    let before = bytes.from_list(xs)
    xs.push(98)
    assert before == b"a"
    for i in 0..3 {
        assert bytes.from_list(xs) == b"ab"
    }
    assert bytes_at_end() == b"a"
}
test "concat keeps old copies and reuses a replaced local" {
    let mut text = ""
    for i in 0..100 {
        text = text.concat("abc")
    }
    let before = text
    text = text.concat("!")
    assert before == "abc".repeat(100)
    assert text == before.concat("!")
    assert text.concat("") == text
}
test "an unreserved object cursor keeps indexed reads and bounds" {
    let c = Cursor { tokens: [97, 98], pos: 0 }
    assert cursor_len(c) == 2 as size
    c.pos += 1
    assert c.tokens[c.pos] == 98 as u8
}
"#;
    let (files, tables) = checked(&[source.into()]);
    let p = lower(&files, &tables).unwrap();
    assert!(!p.reservations);
    let scrutinee = |name: &str| {
        let f = p.functions.iter().find(|f| f.name == name).unwrap();
        let ir::ExprKind::Match(value, _) = &f.body.tail.as_ref().unwrap().kind else {
            panic!("expected a match in {name}")
        };
        &value.kind
    };
    assert!(matches!(scrutinee("inspect"), ir::ExprKind::Borrow(_)));
    assert!(matches!(
        scrutinee("transfer"),
        ir::ExprKind::Read(_, ir::Use::Move)
    ));
    let bytes = p
        .functions
        .iter()
        .find(|f| f.name == "bytes_at_end")
        .unwrap();
    let ir::ExprKind::Builtin(ir::Builtin::BytesFromList, args) =
        &bytes.body.tail.as_ref().unwrap().kind
    else {
        panic!("expected a byte conversion")
    };
    assert!(matches!(args[0].kind, ir::ExprKind::Read(_, ir::Use::Move)));
    for emitter in [Emitter::C, Emitter::Rust] {
        for (name, outcome) in outcomes(
            &[source.into()],
            emitter,
            &format!("reads-{}", emitter.name()),
        ) {
            assert_eq!(outcome, "passed None", "{name}");
        }
    }
}

// A lowering may drop a copy the source semantics makes, never add one
// (BendRT §2). Laser's copies are Pilot's snapshots and copying operations;
// P50–P54 drop some, and every deep copy left in the IR is pinned here. A
// count above its pin is a copy the lowering added, unless the program
// itself changed; a count below it is an elision to record by lowering the pin.
// @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P50: preserve snapshots only where later operands can change them
// @ref LLP 0003.048#3-affinity-buys-consistency-a-collector-free-runtime-and-free-parallel-safety — the rule this pins
#[test]
fn deep_copies_stay_at_their_pinned_counts() {
    let ladder = |step: &str| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../ladder")
            .join(step)
            .join("laser");
        let mut paths: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
            .collect();
        paths.sort();
        paths
            .iter()
            .map(|p| std::fs::read_to_string(p).unwrap())
            .collect::<Vec<_>>()
    };
    let records = vec![
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/native/records.lsr"),
        )
        .unwrap(),
    ];
    // (fixture, sources, lowered from `main`, pinned deep copies)
    let pins = [
        ("key_encoder", example("key_encoder"), false, 2),
        ("tests/native/records.lsr", records, false, 8),
        ("ladder/02-lexer", ladder("02-lexer"), true, 17),
        ("ladder/04-parser", ladder("04-parser"), true, 89),
    ];
    for (fixture, sources, main, pinned) in pins {
        let (files, tables) = checked(&sources);
        let selected;
        let files = if main {
            selected = lower::reachable::from_main(&files, &tables);
            &selected
        } else {
            &files
        };
        let p = lower::lower_with_host(files, &tables, main).unwrap();
        let mut per_item: Vec<(&str, usize)> = vec![];
        let bodies = p
            .functions
            .iter()
            .map(|f| (f.name.as_str(), &f.body))
            .chain(p.tests.iter().map(|t| (t.name.as_str(), &t.body)));
        for (name, body) in bodies {
            let mut n = 0;
            deep_copies_in_block(body, &mut n);
            if n > 0 {
                per_item.push((name, n));
            }
        }
        let total: usize = per_item.iter().map(|(_, n)| n).sum();
        assert!(
            total <= pinned,
            "{fixture}: {total} deep copies, pinned at {pinned}; the lowering added a copy unless the program changed: {per_item:?}"
        );
        assert!(
            total == pinned,
            "{fixture}: {total} deep copies, pinned at {pinned}; lower the pin to record the elision: {per_item:?}"
        );
    }
}

/// Counts `Use::Clone` reads. An explicit `.clone()` is `Builtin::Clone` over
/// a borrow, so it is not counted: the source spelled it.
fn deep_copies_in_block(b: &ir::Block, n: &mut usize) {
    for stmt in &b.stmts {
        match stmt {
            ir::Stmt::Let(_, e) | ir::Stmt::Expr(e) | ir::Stmt::Assert(e) => deep_copies(e, n),
            ir::Stmt::Assign(p, e, _) => {
                deep_copies_in_place(p, n);
                deep_copies(e, n);
            }
        }
    }
    if let Some(e) = &b.tail {
        deep_copies(e, n);
    }
}

fn deep_copies_in_place(p: &ir::Place, n: &mut usize) {
    for proj in &p.proj {
        if let ir::Proj::Index(i) = proj {
            deep_copies(i, n);
        }
    }
}

// Exhaustive on purpose: a new expression form must say where its copies are.
fn deep_copies(e: &ir::Expr, n: &mut usize) {
    use ir::ExprKind as K;
    match &e.kind {
        K::Read(p, use_) => {
            *n += usize::from(*use_ == ir::Use::Clone);
            deep_copies_in_place(p, n);
        }
        K::Borrow(p) | K::BorrowMut(p) => deep_copies_in_place(p, n),
        K::Call(_, xs) | K::Builtin(_, xs) | K::Variant(_, xs) | K::Tuple(xs) | K::List(xs) => {
            xs.iter().for_each(|x| deep_copies(x, n))
        }
        K::Arith(_, _, a, b)
        | K::FloatArith(_, a, b)
        | K::Compare(_, a, b)
        | K::And(a, b)
        | K::Or(a, b) => {
            deep_copies(a, n);
            deep_copies(b, n);
        }
        K::BorrowTemp(a)
        | K::ViewOf(a)
        | K::FloatNeg(a)
        | K::FloatCast(a)
        | K::Not(a)
        | K::Neg(_, a)
        | K::Cast(_, a)
        | K::Reserved(_, a)
        | K::Trapped(_, _, a) => deep_copies(a, n),
        K::If(c, a, b) => {
            deep_copies(c, n);
            deep_copies_in_block(a, n);
            if let Some(b) = b {
                deep_copies_in_block(b, n);
            }
        }
        K::Match(s, arms) => {
            deep_copies(s, n);
            for arm in arms {
                if let Some(g) = &arm.guard {
                    deep_copies(g, n);
                }
                deep_copies(&arm.body, n);
            }
        }
        K::Block(b) | K::Loop(_, b) => deep_copies_in_block(b, n),
        K::While(_, c, b) => {
            deep_copies(c, n);
            deep_copies_in_block(b, n);
        }
        K::ForRange(_, _, a, b, _, body) => {
            deep_copies(a, n);
            deep_copies(b, n);
            deep_copies_in_block(body, n);
        }
        K::ForEach(_, _, xs, _, body) => {
            deep_copies(xs, n);
            deep_copies_in_block(body, n);
        }
        K::Return(x) => {
            if let Some(x) = x {
                deep_copies(x, n);
            }
        }
        K::Guard(_, handle, path, inner) => {
            deep_copies_in_place(handle, n);
            for proj in path {
                if let ir::Proj::Index(i) = proj {
                    deep_copies(i, n);
                }
            }
            deep_copies(inner, n);
        }
        K::Int(_)
        | K::Float(_)
        | K::Bool(_)
        | K::Str(_)
        | K::Bytes(_)
        | K::Unit
        | K::Break(_)
        | K::Continue(_)
        | K::Trap(..) => {}
    }
}

mod host {
    //! Host-only race regression: both shims swap `sub` immediately AFTER its
    //! no-follow open returns a descriptor, BEFORE the runtime opens `secret`.
    //! No threads, sleeps, or scheduling assumptions; subsequent reads must reject
    //! the new outside symlink. Replacing the root name also must not retarget Dir.
    use super::*;

    #[test]
    #[cfg(unix)]
    fn directory_descriptors_survive_root_and_component_swaps() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!("native-host-swaps-{}", std::process::id()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(dir.clone());
        std::fs::create_dir_all(&dir).unwrap();
        for emitter in [Emitter::C, Emitter::Rust] {
            let work = dir.join(emitter.name());
            std::fs::create_dir_all(work.join("root/sub")).unwrap();
            std::fs::create_dir_all(work.join("root/a/b")).unwrap();
            std::fs::create_dir_all(work.join("root/a-b")).unwrap();
            std::fs::create_dir_all(work.join("outside")).unwrap();
            std::fs::write(work.join("root/source"), "inside").unwrap();
            std::fs::write(work.join("root/sub/secret"), "inside").unwrap();
            std::fs::write(work.join("outside/source"), "outside").unwrap();
            std::fs::write(work.join("outside/secret"), "outside").unwrap();
            let source = work.join("host-test.txt");
            let binary = work.join("host-test");
            let mut command;
            let text = match emitter {
                Emitter::C => {
                    command = Command::new("cc");
                    command.args(["-std=c11", "-O2", "-w", "-x", "c"]);
                    format!(
                        "{}\n{}\n#define openat test_openat\n{}\n{}",
                        include_str!("runtime.h"),
                        C_SHIM,
                        include_str!("runtime_host.h"),
                        C_MAIN
                    )
                }
                Emitter::Rust => {
                    command = Command::new("rustc");
                    command.args(["--edition", "2021", "--crate-name", "host_test", "-O"]);
                    // Only the call site is replaced; the shim still calls libc openat.
                    let runtime = include_str!("runtime_host.rs");
                    let call = "unsafe { openat(parent.as_raw_fd(), name.as_ptr(),";
                    assert_eq!(runtime.matches(call).count(), 1);
                    let runtime = runtime.replace(
                        call,
                        "unsafe { test_openat(parent.as_raw_fd(), name.as_ptr(),",
                    );
                    let runtime = runtime.replace(
                        "    fn open(parent:",
                        &format!("{RUST_SHIM}\n    fn open(parent:"),
                    );
                    format!("{RUST_MAIN}\n{runtime}")
                }
            };
            std::fs::write(&source, text).unwrap();
            let built = command
                .arg(&source)
                .arg("-o")
                .arg(&binary)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "{}: {}",
                emitter.name(),
                String::from_utf8_lossy(&built.stderr)
            );
            let work = work.canonicalize().unwrap();
            let run = Command::new(&binary)
                .env("HOST_ROOT", work.join("root"))
                .env("HOST_PINNED", work.join("pinned"))
                .env("HOST_OUTSIDE", work.join("outside"))
                .output()
                .unwrap();
            assert!(
                run.status.success(),
                "{}: {}",
                emitter.name(),
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }

    const C_SHIM: &str = r#"
#include <assert.h>
#include <fcntl.h>
#include <unistd.h>
static int test_openat(int parent, const char *name, int flags) {
    int fd = openat(parent, name, flags);
    if (fd >= 0 && !strcmp(name, "sub")) {
        const char *root = getenv("HOST_PINNED");
        char sub[8192], held[8192];
        snprintf(sub, sizeof sub, "%s/sub", root);
        snprintf(held, sizeof held, "%s/held", root);
        assert(rename(sub, held) == 0);
        assert(symlink(getenv("HOST_OUTSIDE"), sub) == 0);
    }
    return fd;
}
"#;

    const C_MAIN: &str = r#"
int main(void) {
    lsr_buf root = lsr_buf_lit(getenv("HOST_ROOT"), strlen(getenv("HOST_ROOT")));
    lsr_host_result acquired = lsr_read_dir(&root);
    assert(acquired.error == -1);
    char nested_path[8192], sibling_path[8192];
    snprintf(nested_path, sizeof nested_path, "%s/a/b", getenv("HOST_ROOT"));
    snprintf(sibling_path, sizeof sibling_path, "%s/a-b", getenv("HOST_ROOT"));
    lsr_buf nested_name = lsr_buf_lit(nested_path, strlen(nested_path));
    lsr_buf sibling_name = lsr_buf_lit(sibling_path, strlen(sibling_path));
    lsr_host_result nested = lsr_read_dir(&nested_name), sibling = lsr_read_dir(&sibling_name);
    assert(nested.error == -1 && sibling.error == -1);
    assert(cmp_lsr_dir(&nested.dir, &sibling.dir) > 0);
    assert(cmp_lsr_dir(&sibling.dir, &nested.dir) < 0);
    drop_lsr_dir(&nested.dir); drop_lsr_dir(&sibling.dir);
    drop_buf(&nested_name); drop_buf(&sibling_name);
    lsr_dir *dir = clone_lsr_dir(&acquired.dir);
    drop_lsr_dir(&acquired.dir);
    assert(rename(getenv("HOST_ROOT"), getenv("HOST_PINNED")) == 0);
    assert(symlink(getenv("HOST_OUTSIDE"), getenv("HOST_ROOT")) == 0);
    lsr_buf name = lsr_buf_lit("source", 6);
    lsr_host_result read = lsr_dir_read(&dir, &name);
    assert(read.error == -1 && read.value.len == 6 && !memcmp(read.value.ptr, "inside", 6));
    drop_buf(&read.value); drop_buf(&name);
    name = lsr_buf_lit("sub/secret", 10);
    read = lsr_dir_read(&dir, &name);
    assert(read.error == -1 && read.value.len == 6 && !memcmp(read.value.ptr, "inside", 6));
    drop_buf(&read.value);
    read = lsr_dir_read(&dir, &name);
    assert(read.error == 3);
    int fd = dir->fd;
    drop_lsr_dir(&dir);
    assert(fcntl(fd, F_GETFD) == -1 && errno == EBADF);
    drop_buf(&name); drop_buf(&root);
}
"#;

    const RUST_SHIM: &str = r#"
    unsafe fn test_openat(parent: c_int, name: *const c_char, flags: c_int) -> c_int {
        let fd = openat(parent, name, flags);
        if fd >= 0 && std::ffi::CStr::from_ptr(name).to_bytes() == b"sub" {
            let root = std::path::PathBuf::from(std::env::var_os("HOST_PINNED").unwrap());
            std::fs::rename(root.join("sub"), root.join("held")).unwrap();
            std::os::unix::fs::symlink(std::env::var_os("HOST_OUTSIDE").unwrap(), root.join("sub")).unwrap();
        }
        fd
    }
"#;

    const RUST_MAIN: &str = r#"
#![allow(dead_code, non_camel_case_types)]
#[derive(Debug, PartialEq)]
enum E_prelude_FsError { NotFound, Denied, Exists, Escapes, NotADirectory, Io(String) }
fn main() {
    let root = std::env::var("HOST_ROOT").unwrap();
    let dir = host::read_dir(&root).unwrap();
    let nested = host::read_dir(&format!("{root}/a/b")).unwrap();
    let sibling = host::read_dir(&format!("{root}/a-b")).unwrap();
    assert!(nested > sibling);
    assert!(sibling < nested);
    let copy = dir.clone();
    drop(dir);
    std::fs::rename(&root, std::env::var_os("HOST_PINNED").unwrap()).unwrap();
    std::os::unix::fs::symlink(std::env::var_os("HOST_OUTSIDE").unwrap(), &root).unwrap();
    assert_eq!(host::read(&copy, &"source".into()).unwrap(), b"inside");
    assert_eq!(host::read(&copy, &"sub/secret".into()).unwrap(), b"inside");
    assert_eq!(host::read(&copy, &"sub/secret".into()), Err(E_prelude_FsError::Escapes));
}
"#;
}

#[test]
fn draft_loop_specifications_check_every_native_jump_path() {
    let sources = [r#"
test "heads and descent" {
  let mut n = 3
  while n > 0 invariant n >= 0 decreases n { n -= 1 }
  for i in 0..3 invariant i < 3 decreases 3 - i { continue }
  for i in 0..0 invariant false { }
}
test "zero trip establishes" { while false invariant false { } }
test "break preserves" {
  let mut n = 0
  for i in 0..2 invariant n == 0 { n += 1
    break }
}
test "continue preserves" {
  let mut n = 0
  while true invariant n == 0 { n += 1
    continue }
}
test "decreases checks while" { while true decreases 1 { } }
test "decreases checks for" { for i in 0..3 decreases i { } }
test "negative measure" { while true decreases -1 { } }
test "labeled jump preserves inner" {
  let mut n = 0
  'outer: while n < 2 invariant n <= 2 {
    for i in 0..2 invariant n == 0 { n += 1
      continue 'outer }
  }
}
"#
    .to_owned()];
    let expected = [
        "passed None",
        "trap Some(\"E_INVARIANT_FAILED\")",
        "trap Some(\"E_INVARIANT_FAILED\")",
        "trap Some(\"E_INVARIANT_FAILED\")",
        "trap Some(\"E_DECREASES_FAILED\")",
        "trap Some(\"E_DECREASES_FAILED\")",
        "trap Some(\"E_DECREASES_FAILED\")",
        "trap Some(\"E_INVARIANT_FAILED\")",
    ];
    for emitter in [Emitter::C, Emitter::Rust] {
        let results = outcomes(
            &sources,
            emitter,
            &format!("specification-{}", emitter.name()),
        );
        assert_eq!(results.len(), expected.len());
        for ((name, actual), expected) in results.into_iter().zip(expected) {
            assert_eq!(actual, expected, "{} {name}", emitter.name());
        }
    }
}

#[test]
fn draft_native_erases_ghost_work_and_refuses_recursive_measures() {
    let source = r#"fn probe() { ghost let ignored = 1 / 0 }
property "erased" { assert false }
test "default ghost erasure" { probe() }
"#
    .to_owned();
    for emitter in [Emitter::C, Emitter::Rust] {
        let results = outcomes(
            &[source.clone()],
            emitter,
            &format!("ghost-{}", emitter.name()),
        );
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].1, "passed None");
        let (files, tables) = checked(&[
            "fn down(n: i53) -> i53 decreases n { n }\ntest \"refuse\" { assert down(1) == 1 }"
                .into(),
        ]);
        let errors = lower(&files, &tables).unwrap_err();
        assert!(errors.iter().any(|e| e.what == "function decreases clause"));
    }
}

#[test]
fn decreases_checks_only_iterations_that_run() {
    let source = include_str!("../../../tests/conformance/specification/decreases_zero_trip.lsr");
    for emitter in [Emitter::C, Emitter::Rust] {
        let results = outcomes(
            &[source.into()],
            emitter,
            &format!("zero-trip-{}", emitter.name()),
        );
        assert_eq!(results.len(), 5);
        for (name, outcome) in results {
            assert_eq!(outcome, "passed None", "{} {name}", emitter.name());
        }
    }
}

#[path = "tests/build7.rs"]
mod build7;
