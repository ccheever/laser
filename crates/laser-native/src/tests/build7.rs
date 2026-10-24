use super::*;
use ir::{ExprKind, Proj, Use};

fn copies() -> ir::Program {
    let sources = [
        include_str!("../../../../tests/native/borrow_fields.lsr"),
        include_str!("../../../../tests/native/match_temporary.lsr"),
        include_str!("../../../../tests/native/utf8_transfer.lsr"),
        include_str!("../../../../tests/native/match_own.lsr"),
    ];
    let (files, tables) = checked(&sources.map(str::to_owned));
    lower(&files, &tables).unwrap()
}

#[test]
fn field_arguments_borrow_and_dead_utf8_arguments_move() {
    let p = copies();
    let function = |name: &str| p.functions.iter().find(|f| f.name == name).unwrap();
    let ExprKind::Call(_, args) = &function("inspect").body.tail.as_ref().unwrap().kind else {
        panic!()
    };
    assert!(
        matches!(&args[0].kind, ExprKind::Borrow(p) if matches!(p.proj.as_slice(), [Proj::TupleField(0)]))
    );
    let decode = format!("{:?}", function("decode").body);
    assert!(decode.contains("StrFromUtf8"));
    assert!(!decode.contains("Clone"), "{decode}");
    let still_live = format!("{:?}", function("still_live").body);
    assert!(still_live.contains("Clone"), "{still_live}");
    let ExprKind::Match(_, arms) = &function("payload").body.tail.as_ref().unwrap().kind else {
        panic!()
    };
    assert!(matches!(arms[0].body.kind, ExprKind::Read(_, Use::Move)));
    let repeated = format!("{:?}", function("payload_loop").body);
    assert!(!repeated.contains("Clone"), "{repeated}");
    let bound = format!("{:?}", function("move_bound").body);
    assert!(!bound.contains("Clone"), "{bound}");
}

fn counted(program: &ir::Program, label: &str) -> Vec<u64> {
    count_output(
        program,
        label,
        r#"
int main(void) {
    lsr_alloc_count = 0;
    t_0();
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    lsr_buf payload = f_payload();
    if (payload.len != 1024) return 1;
    drop_buf(&payload);
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_decode_case() != 1024) return 2;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_bound_case() != 2048) return 3;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_bound_both_case() != 2048) return 4;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    return 0;
}
"#,
    )
}

fn count_output(program: &ir::Program, label: &str, body: &str) -> Vec<u64> {
    let mut source = emit_c::emit(program, false).replace(
        "int main(int argc, char **argv)",
        "int fixture_main(int argc, char **argv)",
    );
    source.push_str(body);
    count_source(source, label)
}

fn count_source(source: String, label: &str) -> Vec<u64> {
    let dir = scratch(label);
    let path = dir.join("counted.c");
    let binary = dir.join("counted");
    std::fs::write(&path, source).unwrap();
    let output = Command::new("cc")
        .args(["-std=c11", "-O2", "-w", "-DLSR_COUNT_ALLOC"])
        .arg(path)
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
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|s| s.parse().unwrap())
        .collect()
}

#[test]
fn live_record_matches_and_template_holes_do_not_copy_unrelated_storage() {
    let sources = [
        include_str!("../../../../tests/native/match_record_alloc.lsr").to_owned(),
        include_str!("../../../../tests/native/template_alloc.lsr").to_owned(),
    ];
    let (files, tables) = checked(&sources);
    let p = lower(&files, &tables).unwrap();
    let inspect = p
        .functions
        .iter()
        .find(|f| f.name == "inspect_record")
        .unwrap();
    assert!(matches!(&inspect.body.tail.as_ref().unwrap().kind,
        ExprKind::Match(subject, _) if matches!(subject.kind, ExprKind::Borrow(_))));
    let greet = p.functions.iter().find(|f| f.name == "greet").unwrap();
    assert!(!format!("{:?}", greet.body).contains("Clone"));
    let counts = count_output(
        &p,
        "build7-round2-copies",
        r#"
int main(void) {
    lsr_alloc_count = 0;
    if (f_record_case() != 1020000) return 1;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_own_receiver_case() != 1024) return 2;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_greet_case() != 1026000) return 3;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_template_append_case() != 102400) return 4;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_template_concat_case() != 102400) return 5;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_template_large_case() != 200000) return 6;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    lsr_alloc_count = 0;
    if (f_template_while_case() != 102400) return 7;
    printf("%llu\n", (unsigned long long)lsr_alloc_count);
    return 0;
}
"#,
    );
    println!("round 2 allocations: {counts:?}");
    // Includes setup: 1,009 allocations plus one name clone per record call;
    // one owned payload; three allocations per greeting; amortized appends.
    assert_eq!(counts, [2009, 1, 3001, 9, 9, 13, 9]);
}

#[test]
fn guarded_matches_and_loop_locals_keep_allocation_bounds() {
    let sources = [
        include_str!("../../../../tests/native/match_guards.lsr").to_owned(),
        include_str!("../../../../tests/native/utf8_transfer.lsr").to_owned(),
    ];
    let (files, tables) = checked(&sources);
    let p = lower(&files, &tables).unwrap();
    let counts = count_output(
        &p,
        "build7-round3-transfers",
        r#"
int main(void) {
    #define COUNT(F, N) do { \
        lsr_alloc_count = 0; if (f_##F() != (N)) return 1; \
        printf("%llu\n", (unsigned long long)lsr_alloc_count); \
    } while (0)
    COUNT(guard_read_case, 4096);
    COUNT(guard_local, 4096);
    COUNT(guard_result_case, 4096);
    COUNT(guard_record_case, 2);
    COUNT(three_guards_case, 9);
    COUNT(nested_guards_case, 4096);
    COUNT(consuming_guard_case, 4096);
    COUNT(guard_return_case, 4096);
    COUNT(loop_local_match, 40960);
    COUNT(loop_local_utf8, 40960);
    COUNT(while_local_utf8, 40960);
    COUNT(loop_local_utf8_break, 4096);
    return 0;
}
"#,
    );
    println!("round 3 transfer allocations: {counts:?}");
    assert_eq!(counts, [1, 1, 1, 4, 1, 1, 2, 1, 10, 20, 20, 2]);
}

#[test]
fn byte_slice_traps_with_pilots_message_before_allocating() {
    let (files, tables) =
        checked(&[include_str!("../../../../tests/native/bytes_slice.lsr").to_owned()]);
    let p = lower(&files, &tables).unwrap();
    for emitter in [Emitter::C, Emitter::Rust] {
        let dir = scratch(&format!("build7-slice-traps-{}", emitter.name()));
        let built = match build(&files, &tables, emitter, Mode::Tests, &dir) {
            Ok(built) => built,
            Err(BuildError::Unsupported(items)) => panic!("unsupported: {items:?}"),
            Err(BuildError::Toolchain(message)) => panic!("{message}"),
        };
        for i in 2..4 {
            let outcome = run_test(&built.binary, i);
            assert_eq!(outcome.status, "trap");
            assert_eq!(outcome.code.as_deref(), Some("E_INDEX_OUT_OF_RANGE"));
            assert_eq!(
                outcome.message.as_deref(),
                Some("byte slice outside bounds")
            );
        }
    }
    // Catch only this expected trap in the allocation probe. Bounds must be
    // checked before allocating or copying a range.
    let mut source = emit_c::emit(&p, false).replace(
        "int main(int argc, char **argv)",
        "int fixture_main(int argc, char **argv)",
    );
    source = source.replacen(
        "    fflush(stdout);",
        r#"
    if (strcmp(code, "E_INDEX_OUT_OF_RANGE") == 0 &&
        strcmp(message, "byte slice outside bounds") == 0) {
        printf("%llu\n", (unsigned long long)lsr_alloc_count);
        exit(0);
    }
    fflush(stdout);"#,
        1,
    );
    source.push_str("\nint main(void) { lsr_alloc_count = 0; t_3(); return 1; }\n");
    assert_eq!(count_source(source, "build7-slice-count"), [0]);
}

#[test]
fn each_hidden_copy_has_an_allocation_bound_and_field_copy_control() {
    let mut p = copies();
    // Field borrowing was already present in the entering branch. The other
    // three bounds fail its lowering; the copying field control pins P50 too.
    assert_eq!(counted(&p, "build7-copies"), [1, 1, 2, 1, 2]);
    let inspect = p
        .functions
        .iter_mut()
        .find(|f| f.name == "inspect")
        .unwrap();
    let ExprKind::Call(_, args) = &mut inspect.body.tail.as_mut().unwrap().kind else {
        panic!()
    };
    let ExprKind::Borrow(place) = &args[0].kind else {
        panic!()
    };
    args[0].kind = ExprKind::BorrowTemp(Box::new(ir::Expr {
        ty: place.ty.clone(),
        kind: ExprKind::Read(place.clone(), Use::Clone),
    }));
    assert_eq!(counted(&p, "build7-field-copy-control"), [1001, 1, 2, 1, 2]);
}
