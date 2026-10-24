use super::parser_integration::{checked, errors};
use super::*;

#[test]
fn i0_trace_value_contract_and_test_boundary() {
    errors("test \"probe\" { trace_value(42) }", &[]);
    errors("fn bad() { trace_value(42) }", &["E_UNSUPPORTED"]);
}

#[test]
fn p14_heterogeneous_integer_shift_counts() {
    errors(
        "fn shift(n: i64, shift: i53) -> i64 ! {trap} { n >> shift }",
        &[],
    );
    errors(
        "fn shift(n: u8, shift: size) -> u8 ! {trap} { n << shift }",
        &[],
    );
    errors("fn bad(n: i64) { n >> 1.0 }", &["E_TYPE_MISMATCH"]);
}

fn rejects(source: &str, code: &str) -> Diagnostics {
    let (_, diags) = checked(source);
    has(&diags, code);
    diags
}

#[test]
fn branch_closure_captures_are_checked_at_await() {
    errors(
        "async fn work(xs: []i53, flag: bool) { let f = if flag { || xs[0] } else { || 0 }\n let _ = await yield_now()\n assert f() == 1 }",
        &["E_CLOSURE_CAPTURES_VIEW", "E_UNSUPPORTED"],
    );
    for branch in [
        "if flag { || xs[0] } else { || ys[0] }",
        "match flag { true => || xs[0], false => || ys[0] }",
        "if flag { if flag { || xs[0] } else { || 0 } } else { || ys[0] }",
    ] {
        let source = format!(
            "async fn work(xs: []i53, ys: []i53, flag: bool) {{ let f = {branch}\n let alias = f.clone()\n let nested = || alias()\n let _ = await yield_now()\n assert nested() == 1 }}"
        );
        errors(
            &source,
            &[
                "E_CLOSURE_CAPTURES_VIEW",
                "E_CLOSURE_CAPTURES_VIEW",
                "E_UNSUPPORTED",
            ],
        );
        let (tables, diags) = checked(&source);
        let captures = diags
            .items
            .iter()
            .filter(|d| d.code == "E_CLOSURE_CAPTURES_VIEW")
            .collect::<Vec<_>>();
        assert!(captures[0].message.contains("view xs;"));
        assert!(captures[1].message.contains("view ys;"));
        assert!(tables.closures.values().all(|c| c.escaping));
    }
}

#[test]
fn joined_closure_captures_are_checked_at_other_escapes() {
    for branch in [
        "if flag { || xs[0] } else { || ys[0] }",
        "match flag { true => || xs[0], false => || ys[0] }",
    ] {
        errors(
            &format!(
                "type Callback = fn() -> i53 ! {{trap}}\nfn work(xs: []i53, ys: []i53, flag: bool) -> Callback {{ let f = {branch}\n f }}"
            ),
            &["E_CLOSURE_CAPTURES_VIEW", "E_CLOSURE_CAPTURES_VIEW"],
        );
    }
}

#[test]
fn local_and_owned_closures_remain_valid() {
    errors(
        "fn work(xs: []i53, flag: bool) { let f = if flag { || xs[0] } else { || 0 }\n assert f() == 1 }",
        &[],
    );
    errors(
        "async fn work(flag: bool) { let xs = [1]\n let f = if flag { || xs[0] } else { || 0 }\n let _ = await yield_now()\n assert f() == 1 }",
        &[],
    );
    errors(
        "async fn work(xs: []i53, flag: bool) { { let f = if flag { || xs[0] } else { || 0 }\n assert f() == 1 }\n let _ = await yield_now() }",
        &["E_UNSUPPORTED"],
    );
}

#[test]
fn a1_g7_objects_cannot_own_resources() {
    let diags = rejects("type Holder = { scope: Scope }", "E_RESOURCE_IN_OBJECT");
    let diag = diags
        .items
        .iter()
        .find(|d| d.code == "E_RESOURCE_IN_OBJECT")
        .unwrap();
    assert_eq!(
        diag.message,
        "an object field may hold a resource only as Handle<R>"
    );
    assert!(
        diag.rewrite
            .as_ref()
            .is_some_and(|r| r.edits.iter().any(|e| e.text == "Handle<Scope>"))
    );
    errors("type Holder = { scope: Handle<Scope> }", &[]);
    errors(
        "value type Holder = { scope: Scope }\nasync fn f() { let h = Holder { scope: Scope.new() }\n h.scope.close() }",
        &[],
    );
    rejects(
        "type Holder<T> = { value: T }\nfn f() { let h = Holder { value: Scope.new() } }",
        "E_RESOURCE_IN_OBJECT",
    );
}

#[test]
fn a2_floats_are_not_ord_or_hash_but_have_ieee_operators() {
    errors(
        "fn g<T: Ord>(x: T) {}\nfn f() { g(1.0) }",
        &["E_MISSING_BOUND"],
    );
    errors(
        "fn g<T: Hash>(x: T) {}\nfn f() { g(1.0) }",
        &["E_MISSING_BOUND"],
    );
    errors(
        "fn f() { let mut xs = [1.0, 2.0]\n xs.sort() }",
        &["E_MISSING_BOUND"],
    );
    errors(
        "fn f(x: f64, y: f64) -> bool ! {} { x < y || x == y || x != y }",
        &[],
    );
}

#[test]
fn g1_indirect_calls_keep_the_callable_contract() {
    // Build 9: isolated fakes grant no host authority, including via a function item.
    errors("fn make_fake() { let make = Caps.fake\n make() }", &[]);
    errors("fn make_fake() { let make = Caps.fake }", &[]);
    errors(
        "test \"fake\" { let make = Caps.fake\n let caps = make() }",
        &[],
    );
    rejects(
        "fn take(own xs: List<i53>) {}\nfn bad() { let xs = [1]\n let f = take\n f(xs)\n xs.len() }",
        "E_USE_AFTER_MOVE",
    );
    rejects(
        "fn change(inout n: i53) { n = 1 }\nfn bad() { let f = change\n let n = 0\n f(n) }",
        "E_ASSIGN_IMMUTABLE",
    );
    rejects(
        "fn read() -> i53 uses clock { clock.now() }\nfn main(caps: Caps) { let f = read\n f() }",
        "E_CAPABILITY_NOT_PROVIDED",
    );
    errors(
        "fn read() -> i53 uses clock { clock.now() }\ntest \"read\" { let caps = Caps.fake()\n provide caps.clock as clock { let f = read\n f() } }",
        &[],
    );
}

#[test]
fn g2_constants_are_typed_before_bodies_and_cycles_rejected() {
    errors(
        "fn wrong() -> bool { N }\nconst N = 1",
        &["E_TYPE_MISMATCH"],
    );
    errors("fn right() -> i53 { A }\nconst A = B\nconst B = 1", &[]);
    rejects("const A = B\nconst B = A", "E_CANNOT_INFER");
    rejects("const A: i53 = B\nconst B: i53 = A", "E_CANNOT_INFER");
}

#[test]
fn g3_frozen_payloads_and_readonly_views_are_immutable() {
    errors(
        "frozen type Cell = { n: i53 }\nfn bad() { let mut c = Cell { n: 0 }\n c.n = 1 }",
        &["E_ASSIGN_IMMUTABLE"],
    );
    errors(
        "fn bad(inout xs: []i53) { xs[0] = 1 }",
        &["E_ASSIGN_IMMUTABLE"],
    );
    errors(
        "frozen type Cell = { n: i53 }\nfn good() { let mut c = Cell { n: 0 }\n c = Cell { n: 1 } }",
        &[],
    );
}

#[test]
fn g4_shorthand_patterns_preserve_borrowed_fields() {
    errors(
        "value type Row = { xs: List<i53> }\nfn bad(row: Row) -> List<i53> { match row { Row { xs } => xs } }",
        &["E_MOVE_OUT_OF_PLACE"],
    );
    errors(
        "value type Row = { xs: List<i53> }\nfn good(own row: Row) -> List<i53> { match row { Row { xs } => xs } }",
        &[],
    );
}

#[test]
fn g5_closure_captures_check_enclosing_move_state() {
    rejects(
        "fn bad() { let xs = [1]\n let ys = xs\n let f = || xs.len() }",
        "E_USE_AFTER_MOVE",
    );
    rejects(
        "value type Row = { xs: List<i53> }\nfn bad() { let r = Row { xs: [1] }\n let ys = r.xs\n let f = || r.xs.len() }",
        "E_USE_AFTER_MOVE",
    );
}

#[test]
fn g6_async_methods_capture_the_receiver() {
    rejects(
        "value type Worker = { xs: List<i53> }\nimpl Worker { async fn count(self) -> size { self.xs.len() } }\nfn escape(w: Worker) -> Future<size> { w.count() }",
        "E_CLOSURE_CAPTURES_VIEW",
    );
    errors(
        "value type Worker = { xs: List<i53> }\nimpl Worker { async fn count(own self) -> size { self.xs.len() } }\nfn escape(own w: Worker) -> Future<size> { w.count() }",
        &[],
    );
}

#[test]
fn g8_discarded_resource_temporaries_stay_accountable() {
    rejects("fn bad() { Scope.new() }", "E_RESOURCE_UNCLOSED");
    rejects("fn bad() { let _ = Scope.new() }", "E_RESOURCE_UNCLOSED");
    rejects(
        "fn bad() { let (_, n) = (Scope.new(), 1) }",
        "E_RESOURCE_UNCLOSED",
    );
    errors("async fn good() { Scope.new().close() }", &[]);
}

#[test]
fn g9_short_circuit_merges_skipped_resource_paths() {
    rejects(
        "async fn bad() { let s = Scope.new()\n false && { s.close()\n true } }",
        "E_RESOURCE_UNCLOSED",
    );
    rejects(
        "async fn bad() { let s = Scope.new()\n true || { s.close()\n false } }",
        "E_RESOURCE_UNCLOSED",
    );
}

#[test]
fn k2_assignments_cannot_hide_region_captures() {
    rejects(
        "fn bad() { let mut go: fn() -> i53 ! {alloc} = || promote(0)\n region r { let n = r.new(1)\n go = || promote(n) }\n go() }",
        "E_REGION_ESCAPE",
    );
    errors(
        "fn good() { region r { let n = r.new(1)\n let go = || promote(n)\n go() } }",
        &[],
    );
}

#[test]
fn k3_assignment_checks_rhs_before_restoring_ownership() {
    rejects(
        "fn bad() { let mut xs = [1]\n let ys = xs\n xs = xs }",
        "E_USE_AFTER_MOVE",
    );
    errors(
        "fn good() { let mut xs = [1]\n let ys = xs\n xs = [2]\n xs.len() }",
        &[],
    );
}

#[test]
fn k4_let_and_for_patterns_must_be_irrefutable() {
    let d = rejects(
        "fn bad(o: Option<i53>) { let Some(x) = o }",
        "E_NONEXHAUSTIVE_MATCH",
    );
    assert!(d.items.iter().any(|d| d.message.contains("None")));
    rejects(
        "fn bad() { for Some(x) in [Some(1), None] { x } }",
        "E_NONEXHAUSTIVE_MATCH",
    );
    errors(
        "fn good() { let (x, y) = (1, 2)\n for n in [x, y] { n } }",
        &[],
    );
}

#[test]
fn k6_only_infallible_casts_are_permitted() {
    errors("fn bad(n: i64) -> i53 { n as i53 }", &["E_TYPE_MISMATCH"]);
    errors("fn bad(n: f64) -> i64 { n as i64 }", &["E_TYPE_MISMATCH"]);
    errors("fn good(n: i32) -> i64 ! {} { n as i64 }", &[]);
    errors("fn good(n: size) -> u64 ! {} { n as u64 }", &[]);
    errors(
        "fn good(n: i64) -> Option<i53> ! {} { i53.try_from(n) }",
        &[],
    );
}

#[test]
fn k7_map_indexing_requires_ord_and_is_a_place() {
    rejects("fn bad(m: Map<f64, i53>) { m[1.0] }", "E_MISSING_BOUND");
    errors(
        "fn bad(m: Map<i53, List<i53>>) -> List<i53> { m[0] }",
        &["E_MOVE_OUT_OF_PLACE"],
    );
    errors("fn good(m: Map<i53, i53>) -> i53 { m[0] }", &[]);
}

#[test]
fn k8_signed_minimum_literals_are_valid() {
    errors("fn good() -> i64 { -9223372036854775808 }", &[]);
    errors(
        "fn bad() -> i64 { 9223372036854775808 }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "fn bad() -> i64 { -9223372036854775809 }",
        &["E_TYPE_MISMATCH"],
    );
}

#[test]
fn k9_infinite_loop_has_never_type_in_every_context() {
    errors("fn good() -> i53 { loop {} }", &[]);
    errors("fn take(n: i53) {}\nfn good() { take(loop {}) }", &[]);
    errors("fn good() { let n: bool = loop {} }", &[]);
}

#[test]
fn k10_unknown_primitive_associated_functions_are_diagnosed() {
    errors("fn bad() { i53.nope() }", &["E_NO_METHOD"]);
    errors("fn bad(n: i53) { n.nope() }", &["E_NO_METHOD"]);
}

#[test]
fn g1_contracts_survive_aliases_branches_and_inferred_effects() {
    rejects(
        r#"
fn take(own xs: List<i53>) {}
fn other(own xs: List<i53>) {}
fn bad(flag: bool) {
 let xs = [1]
 let f = if flag { take } else { other }
 let alias = f.clone()
 alias(xs)
 xs.len()
}
"#,
        "E_USE_AFTER_MOVE",
    );
    rejects(
        "fn change(inout n: i53) { n = 1 }\nfn bad() { let f = change\n let alias = f\n alias(1) }",
        "E_ASSIGN_IMMUTABLE",
    );
    errors(
        "fn change(inout n: i53) { n = 1 }\nfn good() { let f = change\n let mut n = 0\n f(n) }",
        &[],
    );
    errors(
        "fn g<T: Ord>(x: T) {}\nfn bad() { let f = g\n f(1.0) }",
        &["E_MISSING_BOUND"],
    );
    rejects(
        "pub fn bad() ! {} { let f = later\n f() }\nfn later() { assert false }",
        "E_EFFECT_NOT_DECLARED",
    );
    rejects(
        "fn read() -> i53 { clock.now() }\nfn main(caps: Caps) { let f = read }",
        "E_CAPABILITY_NOT_PROVIDED",
    );
    rejects(
        "fn take(own xs: List<i53>) {}\nfn bad() { let f: fn(List<i53>) = take }",
        "E_TYPE_MISMATCH",
    );
    rejects(
        "fn loose<T>(x: T) {}\nfn strict<T: Ord>(x: T) {}\nfn bad(flag: bool) { let f = if flag { loose } else { strict }\n f(1.0) }",
        "E_MISSING_BOUND",
    );
    let (tables, diags) =
        checked("fn take<T>(own xs: List<T>) {}\nfn good() { let f = take\n f([1]) }");
    clean(&diags);
    let contracts = tables.callables.values().flatten().collect::<Vec<_>>();
    assert!(!contracts.is_empty());
    for c in contracts {
        assert_eq!(c.sig.params[0].1, ParamMode::Own);
        assert!(!crate::infer::unresolved(&c.sig.params[0].2));
        assert!(
            c.type_args
                .iter()
                .all(|(_, ty)| !crate::infer::unresolved(ty))
        );
    }
}

#[test]
fn g8_resource_temporaries_are_transferred_or_borrowed_until_statement_end() {
    rejects(
        "fn read(s: Scope) {}\nfn bad() { read(Scope.new()) }",
        "E_RESOURCE_UNCLOSED",
    );
    rejects(
        "fn bad() { let h = Scope.new().handle() }",
        "E_RESOURCE_UNCLOSED",
    );
    rejects(
        "fn bad() { if true { Scope.new() } }",
        "E_RESOURCE_UNCLOSED",
    );
    errors(
        "async fn take(own s: Scope) { s.close() }\nasync fn good() { let _ = await take(Scope.new()) }",
        &[],
    );
    errors("fn make() -> Scope { Scope.new() }", &[]);
    rejects(
        "fn bad() { let f = || Scope.new().handle() }",
        "E_RESOURCE_UNCLOSED",
    );
}

#[test]
fn k2_region_closure_cannot_escape_through_a_block_result() {
    rejects(
        "fn bad() { let go = { region r { let n = r.new(1)\n || promote(n) } }\n go() }",
        "E_REGION_ESCAPE",
    );
}

#[test]
fn k6_masked_byte_cast_proves_safety() {
    errors(
        r#"
fn byte(n: i64, high: bool) -> u8 ! {trap} {
 let masked = n & 255
 (if high { masked ^ 128 } else { masked }) as u8
}
"#,
        &[],
    );
    errors(
        "fn bad(n: i64) -> u8 { let masked = n & 511\n masked as u8 }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "fn bad() -> u8 { let mut n: i64 = 1\n n = 256\n n as u8 }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "fn bad() { let mut n: i64 = 1\n for i in 0..2 { let byte = n as u8\n n += 256 } }",
        &["E_TYPE_MISMATCH"],
    );
    for kind in [
        "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "i53", "size",
    ] {
        errors(
            &format!("fn good(n: i64) -> Option<{kind}> ! {{}} {{ {kind}.try_from(n) }}"),
            &[],
        );
    }
    errors(
        "fn bad() { let _ = i53.try_from(true) }",
        &["E_TYPE_MISMATCH"],
    );
}
