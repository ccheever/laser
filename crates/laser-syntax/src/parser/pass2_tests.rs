use super::syntax_tests::{roundtrip, structure};
use super::*;

fn equivalent(source: &str, explicit: &str) {
    let mut diagnostics = Diagnostics::new();
    let (actual, _) = parse_file(FileId(0), source, 0, &mut diagnostics);
    let (expected, _) = parse_file(FileId(0), explicit, 0, &mut diagnostics);
    assert!(
        !diagnostics.has_errors(),
        "{source}\n{explicit}\n{diagnostics:?}"
    );
    assert_eq!(
        structure(&actual),
        structure(&expected),
        "{source}\n{explicit}"
    );
    roundtrip(source);
}

#[test]
fn postfix_types_preserve_grouping() {
    for inner in [
        "fn() -> i53",
        "async fn() -> i53",
        "[]i53",
        "[4]i53",
        "i53 where self > 0",
        "[]fn() -> i53",
        "fn() -> (fn() ! {io})",
        "fn() -> i53 ! {io}",
    ] {
        for suffix in ["@r", "where self != 0", "as newtype"] {
            roundtrip(&format!("fn f(r: Region) -> ({inner}) {suffix} todo"));
            roundtrip(&format!("type T = [](({inner}) {suffix})"));
            roundtrip(&format!("type T = [4](({inner}) {suffix})"));
        }
    }
    roundtrip("type T = [](fn() -> i53 @r)\ntype U = [4](i53 where self > 0)");
}

#[test]
fn refinement_type_followers() {
    for source in [
        "type R = { xs: List<i53 where self > 0> }",
        "fn f() -> List<i53 where self > 0> ! {} {}",
        "fn f() -> List<i53 where self > 0> @r todo",
        "type T = List<i53 where self > 0> as newtype",
        "fn f() -> List<i53 where self > 0> uses cap todo",
        "fn f() -> List<i53 where self > 0> todo",
        "const X = f<i53 where self > 0>(1)",
        "const X = obj.f<i53 where self > 0>(1)",
        "fn f() -> List<i53 where self > 0> requires true ensures true {}",
        "type T = (List<i53 where self > 0>,)",
    ] {
        equivalent(
            source,
            &source.replace("<i53 where self > 0>", "<(i53 where self > 0)>"),
        );
    }
}

#[test]
fn refinement_block_operands_and_function_bodies() {
    for source in [
        "type T = List<i53 where self > { 0 }>",
        "type T = List<List<i53 where self > { 0 }>>",
        "fn f() -> List<i53 where self > { 0 }> {}",
        "fn f() -> List<i53 where self > 0> {}",
        "fn f() -> List<List<i53 where self > 0>> {}",
        "type T = List<i53 where self > (0)>",
        "type T = List<bool where self > !false>",
    ] {
        roundtrip(source);
    }
}

#[test]
fn refinement_operators_continue_across_newlines() {
    for op in [">", ">>", ">="] {
        roundtrip(&format!("fn f() -> List<T where self {op}\n0> {{}}"));
    }
    roundtrip("fn f() -> List<T where self >\n{ 0 }> {}\n");
    roundtrip("fn f() -> List<List<T where self >\n0>>\n{}\n");
    equivalent(
        "type R = { xs: List<i53 where self > 0>\nys: List<i53 where self > 1> }",
        "type R = { xs: List<(i53 where self > 0)>\nys: List<(i53 where self > 1)> }",
    );
}

#[test]
fn refinement_closer_splits_assignment() {
    for predicate in ["self > 0", "(self >= 0)", "self", "self >= 0", "self >> 1"] {
        equivalent(
            &format!("fn f() {{ let x: List<i53 where {predicate}>=xs }}"),
            &format!("fn f() {{ let x: List<(i53 where {predicate})> = xs }}"),
        );
    }
    roundtrip("fn f() { let x: List<List<i53 where self >= 0>>=xs }");
    roundtrip("type T = List<i53 where self >= 0>\ntype U = List<i53 where self >=\n0>");
}

#[test]
fn refinement_ambiguities_preserve_predicates_and_initializers() {
    for predicate in [
        "self >= 0 && self <= 10",
        "self > { 0 } + 1",
        "self > (0)",
        "self >\n{ 0 }\n",
        "self > !false",
    ] {
        equivalent(
            &format!("fn f() -> List<T where {predicate}> {{}}"),
            &format!("fn f() -> List<(T where {predicate})> {{}}"),
        );
    }
    for init in ["xs", "xs > 0", "xs >> 1", "f(0 > 1)", "{ 0 > 1 }"] {
        equivalent(
            &format!("fn f() {{ let x: List<T where (self >= 0)>={init} }}"),
            &format!("fn f() {{ let x: List<(T where self >= 0)> = {init} }}"),
        );
    }
    for suffix in ["(1)", "?", " + 1", " - 1", " == x", ".field", "[0]"] {
        equivalent(
            &format!("const X = f<T where self > 0>{suffix}"),
            &format!("const X = f<(T where self > 0)>{suffix}"),
        );
    }
}

#[test]
fn balanced_containers_do_not_promote_column_one_members() {
    for container in ["impl T", "trait T", "resource T"] {
        for indent in ["", "  "] {
            let source = format!(
                "{container} {{\n{indent}fn bad() {{ let x = ) }}\n{indent}fn good() {{}}\n}}\nfn good() {{}}\nconst BAD = )\nfn last() {{}}"
            );
            let mut diagnostics = Diagnostics::new();
            let (file, _) = parse_file(FileId(0), &source, 0, &mut diagnostics);
            assert_eq!(diagnostics.error_count(), 2, "{source}\n{diagnostics:?}");
            assert_eq!(file.items.len(), 2, "{source}\n{file:?}");
            assert_eq!(file.items[0].name().unwrap().name, "good");
            assert_eq!(file.items[1].name().unwrap().name, "last");
        }
    }
}

#[test]
fn provide_control_flow_casts_preserve_grouping() {
    for value in ["return x as Cap", "break x as Cap", "break 'done x as Cap"] {
        roundtrip(&format!("fn f() {{ provide ({value}) as cap {{}} }}"));
    }
}

#[test]
fn dyn_is_an_ordinary_identifier_except_in_trait_object_shape() {
    for source in [
        "type dyn = i53\nfn id(x: dyn) -> dyn { x }",
        "fn id<dyn>(x: dyn) -> dyn { x }",
        "fn id(x: dyn<i53>) -> dyn.Inner { x }",
    ] {
        roundtrip(source);
    }
    let mut d = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), "fn id(x: dyn Trait) {}", 0, &mut d);
    assert_eq!(file.items.len(), 1);
    assert!(d.items.iter().any(|d| d.divergence == Some("D011")));
}

#[test]
fn recovery_words_remain_operands_in_refinement_comparisons() {
    for name in ["use", "struct"] {
        equivalent(
            &format!("const {name} = 0\ntype X = List<i53 where self > {name}>"),
            &format!("const {name} = 0\ntype X = List<(i53 where self > {name})>"),
        );
    }
}

#[test]
fn rust_self_where_bounds_recover_the_body_and_name_the_divergence() {
    let mut d = Diagnostics::new();
    let (file, _) = parse_file(
        FileId(0),
        "fn f() -> i53 where Self: Eq { 1 }\nfn next() {}",
        0,
        &mut d,
    );
    assert!(
        d.items.iter().any(|d| d.divergence == Some("D019")),
        "{d:?}"
    );
    assert_eq!(file.items.len(), 2);
    assert!(matches!(&file.items[0].kind, ItemKind::Fn(f) if matches!(f.body, FnBody::Block(_))));
    roundtrip("type R = i53 where Self > 0");
}
