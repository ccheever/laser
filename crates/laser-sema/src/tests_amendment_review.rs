use super::parser_integration::{checked, errors};
use super::*;

#[test]
fn predicates_reject_nonlocal_exits() {
    for source in [
        "fn f() -> i53 requires { return 3 } ensures result == 9 { 9 }",
        "fn f() -> bool ensures { return true } { false }",
        "type R = i53 where { return true }",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_TYPE_MISMATCH");
    }
    for source in [
        "fn f(x: Option<bool>) -> Option<bool> requires x? { x }",
        "fn f(x: Option<bool>) -> Option<bool> ensures x? { x }",
        "type R = i53 where Some(true)?",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_INVALID_TRY");
    }
    errors(
        "fn f() -> bool requires { let check = || { return true }\n check() } { true }",
        &[],
    );
}

#[test]
fn closure_parameter_aliases_keep_borrowed_origins() {
    let (_, d) = checked(
        "fn bad(xs: []i53) -> fn() -> size { let wrap = |f: fn() -> size| { let g = f\n g }\n wrap(|| xs.len()) }",
    );
    has(&d, "E_VIEW_STORED");
    errors(
        "fn good(xs: []i53) -> size { let wrap = |f: fn() -> size| { let g = f\n g() }\n wrap(|| xs.len()) }",
        &[],
    );
}

#[test]
fn generic_calls_cannot_retain_borrowed_callbacks() {
    for body in [
        "store(f, xs)",
        "let alias = f\n store(alias, xs)",
        "let call = store\n call(f, xs)",
    ] {
        let (_, d) = checked(&format!(
            "fn store<T: Clone>(x: T, inout xs: List<T>) {{ xs.push(x.clone()) }}\nfn bad(f: fn() -> size) {{ let mut xs = List<fn() -> size>.empty()\n {body} }}"
        ));
        has(&d, "E_VIEW_STORED");
    }
    let (_, d) = checked(
        "fn store<T: Clone>(x: T, inout xs: List<T>) { xs.push(x.clone()) }\nfn bad(view: []i53) { let mut xs = List<fn() -> size>.empty()\n store(|| view.len(), xs) }",
    );
    has(&d, "E_VIEW_STORED");
    errors(
        "fn store<T: Clone>(x: T, inout xs: List<T>) { xs.push(x.clone()) }\nfn good(own f: fn() -> size) { let mut xs = List<fn() -> size>.empty()\n store(f, xs) }",
        &[],
    );
}

#[test]
fn consuming_helpers_preserve_all_obligations() {
    for source in [
        "fn bad(own p: Patch<Unresolved>, own current: Unresolved) -> Unresolved { p.apply(current) }",
        "fn bad(own x: Option<i53>, own e: Unresolved) -> Result<i53, Unresolved> { x.ok_or(e) }",
        "fn bad(own p: Patch<List<List<Unresolved>>>, own current: List<List<Unresolved>>) -> List<List<Unresolved>> { p.apply(current) }",
        "type R = List<List<Unresolved>> where false\nfn bad(own rows: List<List<Unresolved>>) -> Option<R> { R.try_new(rows) }",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_RESOURCE_UNCLOSED");
    }
    errors(
        "fn good(own p: Patch<i53>, own x: Option<i53>) -> Result<i53, string> { x.ok_or(\"missing\") }\nfn apply(own p: Patch<i53>) -> i53 { p.apply(1) }",
        &[],
    );
}

#[test]
fn zip_requires_clone_for_both_inputs() {
    for source in [
        "fn bad(xs: List<Unresolved>) -> List<(Unresolved, i53)> { xs.zip([0]) }",
        "fn bad(xs: List<Unresolved>) -> List<(i53, Unresolved)> { [0].zip(xs) }",
        "fn bad<T>(xs: List<T>) -> List<(T, i53)> { xs.zip([0]) }",
        "fn bad<T>(xs: List<T>) -> List<(i53, T)> { [0].zip(xs) }",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_MISSING_BOUND");
    }
    errors(
        "fn good<T: Clone, U: Clone>(xs: List<T>, ys: List<U>) -> List<(T, U)> { xs.zip(ys) }",
        &[],
    );
    errors("fn good() -> List<(i53, string)> { [1].zip([\"a\"]) }", &[]);
}

#[test]
fn generic_dropping_operations_conservatively_preserve_obligations() {
    for source in [
        "fn bad<T>(own xs: List<T>) { let mut ys = xs\n ys.clear() }",
        "fn bad<K: Ord, V>(own rows: List<(K, V)>) -> Result<Map<K, V>, CollisionError<K>> { Map.from_entries(rows, CollisionPolicy.KeepLast) }",
        "fn bad<T: Ord>(own rows: List<T>) -> Result<Set<T>, CollisionError<T>> { Set.from_list(rows, CollisionPolicy.KeepLast) }",
        "fn bad<T>(own x: Option<T>, own fallback: T) -> T { x.unwrap_or(fallback) }",
        "fn bad<T, E>(own x: Result<T, E>) -> Option<T> { x.ok() }",
        "fn bad<T, E>(own x: Result<T, E>) -> Option<E> { x.err() }",
        "fn bad<T, E>(own x: Result<T, E>) -> T { x.unwrap() }",
        "fn bad<T>(own p: Patch<T>, own current: T) -> T { p.apply(current) }",
        "fn bad<E>(own e: E) -> Result<i53, E> { Some(1).ok_or(e) }",
        "fn bad() { let mut xs = List.empty()\n xs.clear() }",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_RESOURCE_UNCLOSED");
    }
    errors("fn good() { let mut xs = [1]\n xs.clear() }", &[]);
}

#[test]
fn refinement_constructors_participate_in_totality_cycles() {
    for source in [
        "type R = i53 where R.try_new(self).is_some()",
        "type A = i53 where B.try_new(self).is_some()\ntype B = i53 where A.try_new(self).is_some()",
        "fn check(x: i53) -> bool { R.try_new(x).is_some() }\ntype R = i53 where check(self)",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_TYPE_MISMATCH");
    }
    errors(
        "type A = i53 where self > 0\ntype B = i53 where A.try_new(self).is_some()",
        &[],
    );
}

#[test]
fn old_operands_resolve_only_entry_bindings() {
    for predicate in [
        "{ let y = x\n old(y) == result }",
        "{ old(result) == result }",
        "{ { old(result) == result } }",
    ] {
        let (_, d) = checked(&format!("fn f(x: i53) -> i53 ensures {predicate} {{ x }}"));
        has(&d, "E_UNRESOLVED_NAME");
    }
    errors(
        "fn f(x: i53) -> i53 ensures { let x = \"shadow\"\n old(x) == result } { x }",
        &[],
    );
}

#[test]
fn postcondition_reads_observe_every_exit_move_state() {
    for source in [
        "fn bad(own xs: List<i53>) -> List<i53> ensures xs.len() == 1 { xs }",
        "fn bad(own xs: List<i53>, flag: bool) -> List<i53> ensures xs.len() == 1 { if flag { return xs }\n [1] }",
        "fn bad(own xs: List<i53>, x: Option<i53>) -> Option<i53> ensures xs.len() == 1 { let moved = xs\n let n = x?\n Some(n) }",
        "value type Pair = { rows: List<i53>, keep: i53 }\nfn bad(own p: Pair) -> List<i53> ensures p.rows.len() == 1 { p.rows }",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_USE_AFTER_MOVE");
    }
    errors(
        "fn good(own xs: List<i53>) -> List<i53> ensures old(xs).len() == result.len() { xs }",
        &[],
    );
    errors(
        "value type Pair = { rows: List<i53>, keep: i53 }\nfn good(own p: Pair) -> List<i53> ensures p.keep == 1 { p.rows }",
        &[],
    );
    errors(
        "fn good(own xs: List<i53>) -> List<i53> ensures xs.len() == result.len() { xs.clone() }",
        &[],
    );
}

#[test]
fn refinement_totality_rejects_direct_and_transitive_for_loops() {
    for source in [
        "type R = i53 where { for _ in 0..self { () }\n true }",
        "fn scan() -> bool { for x in 0..1000000000 { () }\n true }\ntype R = i53 where scan()",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_TYPE_MISMATCH");
    }
    errors("fn scan() -> bool { for x in 0..3 { () }\n true }", &[]);
}

#[test]
fn record_update_borrows_base_through_field_evaluation() {
    for body in [
        "{ ..base, n: { let moved = base\n moved.n } }",
        "{ ..base, n: { base.rows.clear()\n 1 } }",
        "{ ..base, n: { let capture = || base.rows.len()\n 1 } }",
    ] {
        let (_, d) = checked(&format!(
            "value type Pair = {{ n: i53, rows: List<i53> }}\nfn bad(own input: Pair) -> Pair {{ let mut base = input\n {body} }}"
        ));
        has(&d, "E_INOUT_OVERLAP");
    }
    errors(
        "value type Pair = { n: i53, rows: List<i53> }\nfn good(own base: Pair) -> Pair { { ..base, n: base.n } }",
        &[],
    );
}

#[test]
fn inferred_trait_bounds_are_rechecked_after_later_constraints() {
    for source in [
        "fn bad(caps: Caps) { let mut xs = List.empty()\n let _ = json.to_value(xs)\n xs.push(caps.clock) }",
        "fn bad() { let mut xs = List.empty()\n xs.sort()\n xs.push(1.0) }",
    ] {
        let (_, d) = checked(source);
        has(&d, "E_MISSING_BOUND");
    }
    errors(
        "fn good() { let mut xs = List.empty()\n let _ = json.to_value(xs)\n xs.sort()\n xs.push(1) }",
        &[],
    );
}
