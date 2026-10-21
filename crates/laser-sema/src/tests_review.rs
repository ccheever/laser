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
    rejects(
        "fn bad() { let make = Caps.fake\n make() }",
        "E_FORGED_CAPABILITY",
    );
    rejects("fn bad() { let make = Caps.fake }", "E_FORGED_CAPABILITY");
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
