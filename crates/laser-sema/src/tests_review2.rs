use super::parser_integration::{checked, errors};
use super::*;

fn rejects(source: &str, code: &str) {
    let (_, diags) = checked(source);
    has(&diags, code);
}

#[test]
fn s1_callable_field_assignments_do_not_change_sibling_signatures() {
    rejects(
        "object type Pair = { n: fn() -> i53, b: fn() -> bool }\nfn one() -> i53 { 1 }\nfn yes() -> bool { true }\nfn wrong() -> i53 { let p = Pair { n: one, b: yes }\n p.n = one\n let f = p.b\n f() }",
        "E_TYPE_MISMATCH",
    );
    errors(
        "object type Pair = { n: fn() -> i53, b: fn() -> bool }\nfn one() -> i53 { 1 }\nfn yes() -> bool { true }\nfn good() -> bool { let p = Pair { n: one, b: yes }\n p.n = one\n let f = p.b\n f() }",
        &[],
    );
}

#[test]
fn s2_callback_parameters_are_contravariant() {
    rejects(
        "fn strict(f: fn() ! {}) ! {} { f() }\nfn noisy() ! {trap} { assert false }\nfn invoke(g: fn(fn() ! {trap}) ! {}, f: fn() ! {trap}) { g(f) }\nfn bad() { invoke(strict, noisy) }",
        "E_TYPE_MISMATCH",
    );
    errors(
        "fn loose(f: fn() ! {trap}) ! {trap} { f() }\nfn pure() ! {} {}\nfn invoke(g: fn(fn() ! {}) ! {trap}, f: fn() ! {}) { g(f) }\nfn good() { invoke(loose, pure) }",
        &[],
    );
    rejects(
        "fn mutate(inout fs: List<fn() ! {trap}>) {}\nfn bad(inout fs: List<fn() ! {}>) { mutate(fs) }",
        "E_TYPE_MISMATCH",
    );
}

#[test]
fn s3_projection_checks_nested_argument_moves() {
    rejects(
        "value type Pair = { a: List<i53>, b: i53 }\nvalue type W = { n: i53 }\nfn read(p: Pair) -> i53 { p.b }\nfn bad() { let p = Pair { a: [1], b: 2 }\n let moved = p.a\n (W { n: read(p) }).n }",
        "E_USE_AFTER_MOVE",
    );
    errors(
        "value type Pair = { a: List<i53>, b: i53 }\nfn good() -> i53 { let p = Pair { a: [1], b: 2 }\n let moved = p.a\n p.b }",
        &[],
    );
}

#[test]
fn s4_assignments_join_closure_provenance() {
    rejects(
        "fn bad(xs: []i53, flag: bool) -> fn() -> size { let mut f = || xs.len()\n if flag { f = || 0 }\n f }",
        "E_CLOSURE_CAPTURES_VIEW",
    );
    rejects(
        "fn bad(flag: bool) ! {} { let mut f: fn() ! {trap} = || { assert false }\n if flag { f = || () }\n f() }",
        "E_EFFECT_NOT_DECLARED",
    );
}

#[test]
fn s5_resource_field_overwrite_preserves_accountability() {
    rejects(
        "resource R { fn close(own self) ! {} }\nvalue type Holder = { r: R }\nfn bad() -> Holder { let mut h = Holder { r: R {} }\n h.r = R {}\n h }",
        "E_RESOURCE_UNCLOSED",
    );
}

#[test]
fn s6_callable_erasure_checks_generic_bounds() {
    rejects(
        "fn strict<T: Ord>(x: T) {}\nfn accept(f: fn(f64)) {}\nfn bad() { accept(strict) }",
        "E_MISSING_BOUND",
    );
    errors(
        "fn strict<T: Ord>(x: T) {}\nfn accept(f: fn(i53)) {}\nfn good() { accept(strict) }",
        &[],
    );
}

#[test]
fn s7_moved_fields_can_be_reinitialized() {
    errors(
        "value type Pair = { xs: List<i53>, ys: List<i53> }\nfn good() { let mut p = Pair { xs: [1], ys: [3] }\n let old = p.xs\n p.xs = [2]\n p.xs.len()\n p.ys.len() }",
        &[],
    );
    rejects(
        "value type Pair = { xs: List<i53> }\nfn bad() { let mut p = Pair { xs: [1] }\n let old = p.xs\n p.xs = p.xs }",
        "E_USE_AFTER_MOVE",
    );
}

#[test]
fn s8_float_widening_is_infallible() {
    errors("fn widen(x: f32) -> f64 ! {} { x as f64 }", &[]);
    errors(
        "fn narrow(x: f64) -> f32 { x as f32 }",
        &["E_TYPE_MISMATCH"],
    );
}

#[test]
fn s9_generic_callable_fields_support_call_syntax() {
    errors(
        "object type Holder<T> = { value: T }\nfn good() -> i53 { let h = Holder { value: || 1 }\n h.value() }",
        &[],
    );
    errors(
        "object type Holder<T> = { value: T }\nfn good() -> i53 { let h = Holder { value: || 1 }\n (h.value)() }",
        &[],
    );
}

#[test]
fn s10_negative_patterns_respect_signed_range() {
    errors(
        "fn bad(x: i8) { match x { -129 => (), _ => () } }",
        &["E_TYPE_MISMATCH"],
    );
    errors("fn good(x: i8) { match x { -128 => (), _ => () } }", &[]);
}

#[test]
fn g1_break_cannot_escape_a_region() {
    rejects(
        "fn bad() { let x = loop { region r { let n = r.new(1)\n break n } }\n promote(x) }",
        "E_REGION_ESCAPE",
    );
    errors(
        "fn good() { region r { let n = r.new(1)\n let x = loop { break n }\n promote(x) } }",
        &[],
    );
    errors(
        "fn good(r: Region) -> i53 { let n = r.new(1)\n let x = loop { break n }\n promote(x) }",
        &[],
    );
}

#[test]
fn g2_break_preserves_closure_capture_provenance() {
    rejects(
        "type Callback = fn() -> i53 ! {trap}\nfn bad(xs: []i53) -> Callback { loop { break || xs[0] } }",
        "E_CLOSURE_CAPTURES_VIEW",
    );
    errors(
        "fn good(xs: []i53) -> i53 { let f = loop { break || xs[0] }\n f() }",
        &[],
    );
}

#[test]
fn g3_nested_function_results_join_effects() {
    rejects(
        "fn bad(flag: bool, console: Console) ! {} { let f = if flag { || || () } else { || || console.print(\"x\") }\n let inner = f()\n inner() }",
        "E_EFFECT_NOT_DECLARED",
    );
}

#[test]
fn g4_record_rest_cannot_drop_resource_owners() {
    rejects(
        "resource Child { fn close(own self) ! {} }\nvalue type Pair = { n: i53, child: Child }\nfn bad() { let pair = Pair { n: 1, child: Child {} }\n let Pair { n, .. } = pair }",
        "E_RESOURCE_UNCLOSED",
    );
    errors(
        "resource Child { fn close(own self) ! {} }\nvalue type Pair = { n: i53, child: Child }\nfn good(pair: Pair) { match pair { Pair { n, .. } => n } }",
        &[],
    );
}

#[test]
fn g5_discarded_branches_still_need_a_common_type() {
    errors(
        "fn bad(flag: bool) { if flag { 1 } else { false } }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "fn bad(flag: bool) { match flag { true => 1, false => false } }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "fn good(flag: bool) { if flag { 1 }\n if flag { 1 } else { 2 }\n match flag { true => 1, false => 2 } }",
        &[],
    );
}

#[test]
fn s4_provenance_survives_every_branch_and_is_snapshotted_at_capture() {
    for branch in [
        "if flag { f = || 0 } else { f = || ys.len() }",
        "match flag { true => { f = || 0 }, false => () }",
        "flag && { f = || 0\n true }",
        "while flag { f = || 0 }",
        "loop { if flag { break }\n f = || 0\n break }",
    ] {
        rejects(
            &format!(
                "fn bad(xs: []i53, ys: []i53, flag: bool) -> fn() -> size {{ let mut f = || xs.len()\n {branch}\n f }}"
            ),
            "E_CLOSURE_CAPTURES_VIEW",
        );
    }
    rejects(
        "fn bad(xs: []i53) -> fn() -> size { let mut f = || xs.len()\n let g = || f()\n f = || 0\n g }",
        "E_CLOSURE_CAPTURES_VIEW",
    );
    errors(
        "fn good(xs: []i53) -> fn() -> size { let mut f = || xs.len()\n f = || 0\n f }",
        &[],
    );
    errors(
        "fn good(xs: []i53) -> fn() -> size { let mut f = || 0 as size\n let g = || f()\n f = || xs.len()\n g }",
        &[],
    );
}

#[test]
fn s5_s7_resource_replacements_are_tracked_at_the_destination_path() {
    let prefix = "resource R { fn close(own self) ! {} }\nvalue type Pair = { r: R, other: R }\n";
    errors(
        &format!(
            "{prefix}fn good() {{ let mut p = Pair {{ r: R {{}}, other: R {{}} }}\n p.r.close()\n p.r = R {{}}\n p.r.close()\n p.other.close() }}"
        ),
        &[],
    );
    rejects(
        &format!(
            "{prefix}fn bad() {{ let mut p = Pair {{ r: R {{}}, other: R {{}} }}\n p.r.close()\n p.r = R {{}}\n p.other.close() }}"
        ),
        "E_RESOURCE_UNCLOSED",
    );
    errors(
        "value type Inner = { xs: List<i53>, n: i53 }\nvalue type Outer = { inner: Inner }\nfn good() { let mut p = Outer { inner: Inner { xs: [1], n: 2 } }\n let old = p.inner.xs\n p.inner.xs = [2]\n let whole = p }",
        &[],
    );
    rejects(
        "value type Inner = { xs: List<i53> }\nvalue type Outer = { inner: Inner }\nfn bad() { let mut p = Outer { inner: Inner { xs: [1] } }\n let old = p.inner\n p.inner.xs = [2] }",
        "E_USE_AFTER_MOVE",
    );
    errors("fn good() { let mut xs = [[1]]\n xs[0] = [2] }", &[]);
}

#[test]
fn g1_g2_labelled_breaks_keep_region_and_closure_provenance() {
    rejects(
        "fn bad() { let x = 'outer: loop { region r { let n = r.new(1)\n loop { break 'outer n } } }\n promote(x) }",
        "E_REGION_ESCAPE",
    );
    rejects(
        "fn bad(xs: []i53, flag: bool) -> fn() -> size { 'outer: loop { loop { if flag { break 'outer || xs.len() }\n break 'outer || 0 } } }",
        "E_CLOSURE_CAPTURES_VIEW",
    );
    rejects(
        "fn bad() { let f = loop { region r { let n = r.new(1)\n break || promote(n) } }\n f() }",
        "E_REGION_ESCAPE",
    );
}

#[test]
fn g3_function_joins_reverse_parameter_effects_and_union_return_effects() {
    for branch in [
        "if flag { || || () } else { || || console.print(\"x\") }",
        "if flag { || || console.print(\"x\") } else { || || () }",
        "match flag { true => || || (), false => || || console.print(\"x\") }",
        "loop { if flag { break || || () }\n break || || console.print(\"x\") }",
    ] {
        rejects(
            &format!(
                "fn bad(flag: bool, console: Console) ! {{}} {{ let f = {branch}\n let inner = f()\n inner() }}"
            ),
            "E_EFFECT_NOT_DECLARED",
        );
    }
    rejects(
        "fn bad(flag: bool) { let f = if flag { |g: fn() ! {}| () } else { |g: fn() ! {trap}| () }\n f(|| { assert false }) }",
        "E_TYPE_MISMATCH",
    );
    let helpers = "type Pure = fn() ! {}\ntype Noisy = fn() ! {trap}\nfn pure() -> Pure ! {} { || () }\nfn noisy() -> Noisy ! {} { || { assert false } }";
    errors(helpers, &[]);
    rejects(
        &format!(
            "{helpers}\nfn bad(flag: bool) ! {{}} {{ let f = if flag {{ pure }} else {{ noisy }}\n let inner = f()\n inner() }}"
        ),
        "E_EFFECT_NOT_DECLARED",
    );
}

#[test]
fn loop_exit_flow_respects_using_cleanup() {
    errors(
        "resource R { fn close(own self) ! {} }\nfn good() { loop { using r = R {}\n break } }",
        &[],
    );
}

#[test]
fn g5_unused_await_arms_are_statements_and_resources_are_not_silently_dropped() {
    errors(
        "async fn good(flag: bool) { match flag { true => { let _ = await yield_now() }, false => () } }",
        &[],
    );
    rejects(
        "async fn bad(flag: bool) -> bool { match flag { true => { await yield_now() }, false => false } }",
        "E_TYPE_MISMATCH",
    );
    for branch in [
        "if flag { R {} } else { R {} }",
        "match flag { true => { R {} }, false => { R {} } }",
    ] {
        rejects(
            &format!(
                "resource R {{ fn close(own self) ! {{}} }}\nfn bad(flag: bool) {{ {branch} }}"
            ),
            "E_RESOURCE_UNCLOSED",
        );
    }
}
