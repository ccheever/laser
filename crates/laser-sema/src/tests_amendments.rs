use super::parser_integration::{checked, errors};
use super::*;

#[test]
fn fallible_discard_is_explicit_in_every_statement_context() {
    for body in [
        "Some(1)",
        "Some(1)\n 0",
        "{ Some(1) }",
        "if true { Some(1) }",
        "if true { Some(1) } else { Some(2) }",
        "match true { true => Some(1), false => Some(2) }",
        "for x in [1] { Some(x) }",
        "while false { Some(1) }",
        "let x: Result<i53, string> = Ok(1)\n x",
    ] {
        let (_, d) = checked(&format!("fn bad() {{ {body} }}"));
        has(&d, "E_RESULT_DISCARDED");
        let diagnostic = d
            .items
            .iter()
            .find(|d| d.code == "E_RESULT_DISCARDED")
            .unwrap();
        assert!(
            diagnostic
                .rewrite
                .as_ref()
                .unwrap()
                .explains
                .contains("let _")
        );
        assert!(diagnostic.related.iter().any(|r| r.note.contains("D029")));
    }
    errors(
        "fn good() { let _ = Some(1)\n let _ = if true { Some(1) } else { Some(2) }\n 42 }",
        &[],
    );
    errors("fn good() -> Option<i53> { Some(1) }", &[]);
}

#[test]
fn borrowed_callbacks_allow_calls_and_view_captures_but_never_retention() {
    let (t, d) = checked(
        "fn invoke(f: fn() -> size) -> size { f() }\nfn work(xs: []i53) -> size { invoke(|| xs.len()) }",
    );
    clean(&d);
    assert!(t.closures.values().all(|c| !c.escaping));
    errors("fn keep(own f: fn() -> size) -> fn() -> size { f }", &[]);
    for body in [
        "f",
        "let alias = f\n alias",
        "f.clone()",
        "let copy = f.clone()\n copy",
        "if true { f } else { || 0 }",
        "|| f()",
    ] {
        let (_, d) = checked(&format!(
            "fn bad(f: fn() -> size) -> fn() -> size {{ {body} }}"
        ));
        has(&d, "E_VIEW_STORED");
        assert!(d.items.iter().any(|d| d.message.contains("own f")));
    }
    for storage in ["let x = Holder { f: f }", "let x = [f]", "keep(f)"] {
        let (_, d) = checked(&format!(
            "object type Holder = {{ f: fn() -> size }}\nfn keep(own f: fn() -> size) {{}}\nfn bad(f: fn() -> size) {{ {storage} }}"
        ));
        has(&d, "E_VIEW_STORED");
    }
    let (t, d) =
        checked("fn keep(own f: fn() -> size) {}\nfn bad(xs: []i53) { keep(|| xs.len()) }");
    has(&d, "E_CLOSURE_CAPTURES_VIEW");
    assert!(t.closures.values().any(|c| c.escaping));
    errors(
        "fn work(xs: []i53) -> List<size> { [1].map(|n| xs.len()) }",
        &[],
    );
}

#[test]
fn newtypes_are_nominal_and_inherit_inner_properties() {
    let (t, d) = checked(
        "type AccountId = u64 as newtype\nfn work() -> u64 { let id = AccountId.new(42)\n let copy = id\n assert id == copy\n id.inner() }\nfn maybe() -> Option<AccountId> { AccountId.try_new(42) }",
    );
    clean(&d);
    let id = decl(&t, "AccountId");
    assert_eq!(t.def(id).kind, DefKind::Newtype);
    assert_eq!(t.newtype_inners[&id], Ty::Int(IntKind::U64));
    assert!(crate::is_copyable(&t, &Ty::adt(id, vec![])));
    for intrinsic in ["newtype.new", "newtype.try_new", "newtype.inner"] {
        assert!(
            t.defs
                .iter()
                .any(|d| d.builtin.as_deref() == Some(intrinsic))
        );
    }
    errors(
        "type Id = u64 as newtype\nfn bad(x: Id) -> u64 { x }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "type Id = u64 as newtype\nfn bad(x: u64) -> Id { x }",
        &["E_TYPE_MISMATCH"],
    );
    errors(
        "type Id = u64 as newtype\nfn sort(own xs: List<Id>) { let mut ys = xs\n ys.sort() }",
        &[],
    );
}

#[test]
fn refinements_check_total_pure_predicates_and_constructor_rows() {
    let (t, d) = checked(
        "type Name = string where self.scalar_len() <= 64\nfn good() -> Name { Name.new(\"ok\") }\nfn maybe() -> Option<Name> { Name.try_new(\"ok\") }",
    );
    clean(&d);
    let name = decl(&t, "Name");
    assert!(t.refinements.contains_key(&name));
    assert!(sig(&t, "good").effects.contains(Effect::Trap));
    assert!(!sig(&t, "maybe").effects.contains(Effect::Trap));
    for source in [
        "type Bad = i53 where self + 1 > 0",
        "type Bad = i53 where clock.now() > self",
        "type Bad = i53 where self",
        "fn effect() -> bool { assert true\n true }\ntype Bad = i53 where effect()",
        "fn recurse() -> bool { recurse() }\ntype Bad = i53 where recurse()",
        "fn spin() -> bool { loop {} }\ntype Bad = i53 where spin()",
    ] {
        has(&checked(source).1, "E_TYPE_MISMATCH");
    }
}

#[test]
fn contracts_are_retained_with_snapshots_and_asserted_evidence() {
    let (t, d) = checked(
        "fn next(x: i53) -> i53 requires x >= 0 ensures result > old(x) { x + 1 }\nfn pending(x: i53) -> i53 requires x > 0 ensures result > x todo",
    );
    clean(&d);
    assert_eq!(
        d.items
            .iter()
            .filter(|d| d.code == "W_CONTRACT_ASSERTED_NOT_PROVED")
            .count(),
        2
    );
    let c = &t.contracts[&decl(&t, "next")];
    assert_eq!((c.requires.len(), c.ensures.len(), c.olds.len()), (1, 1, 1));
    assert_eq!(t.item_states[&decl(&t, "pending")], ItemState::Incomplete);
    let (t, d) = checked("fn snapshot(xs: List<i53>) ensures old(xs).len() == xs.len() {}");
    clean(&d);
    assert!(sig(&t, "snapshot").effects.contains(Effect::Alloc));
    for source in [
        "fn bad(x: i53) requires x {}",
        "fn bad() ensures result {}",
        "fn bad(x: i53) requires old(x) > 0 {}",
        "fn bad() -> i53 ensures old(result) == result { 1 }",
    ] {
        assert!(checked(source).1.has_errors(), "{source}");
    }
}

#[test]
fn inference_budget_is_per_item_deterministic_and_explicit() {
    let source = "fn good() -> i53 { let n = 1\n n + 2 }\nfn other() { true }";
    clean(&checked(source).1);
    let mut d = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut d);
    let mut c = crate::check::Checker::new(&mut d);
    c.inference_budget = 4;
    c.package(&[file], &[]);
    let exhausted = d
        .items
        .iter()
        .filter(|d| d.code == "E_INFERENCE_BUDGET")
        .collect::<Vec<_>>();
    assert_eq!(exhausted.len(), 1, "{:?}", d.items);
    assert!(exhausted[0].message.contains("annotations"));
}

#[test]
fn obligations_survive_enum_payloads_tuples_and_scope_exit() {
    for source in [
        "fn bad(own u: Unresolved) {}",
        "fn bad(own u: Unresolved) { using v = u }",
        "fn bad(own u: Unresolved) { u.close() }",
        "fn bad(own u: Unresolved) { let e: OpError<NetError> = OpError.Unknown(u) }",
        "fn bad(own u: Unresolved) { let pair = (1, u) }",
        "fn bad(own e: OpError<NetError>) { match e { OpError.Failed(_) => (), OpError.Cancelled => (), OpError.Unknown(u) => () } }",
        "fn bad(own r: Result<Receipt, OpError<NetError>>) { let _ = r }",
    ] {
        has(&checked(source).1, "E_RESOURCE_UNCLOSED");
    }
    errors(
        "fn good(own e: OpError<NetError>) { match e { OpError.Failed(_) => (), OpError.Cancelled => (), OpError.Unknown(u) => u.accept(Uncertainty.Accepted { reason: \"policy\" }) } }",
        &[],
    );
    errors(
        "fn good(own u: Unresolved, owner: Handle<Resolver>) -> Result<(), Closed> { u.transfer(owner) }",
        &[],
    );
    errors(
        "async fn good(own u: Unresolved) -> Result<Resolution, Unresolved> { await u.resolve(StatusQuery.Ask) }",
        &[],
    );
    errors(
        "fn pass(own r: Result<Receipt, OpError<NetError>>) -> Result<Receipt, OpError<NetError>> { let receipt = r?\n Ok(receipt) }",
        &[],
    );
    has(&checked("fn bad(own r: Result<Receipt, OpError<NetError>>) -> Result<Receipt, NetError> { let receipt = r?\n Ok(receipt) }").1, "E_INVALID_TRY");
}

#[test]
fn schemas_accept_data_and_reject_every_non_wire_member() {
    let (t, d) = checked(
        "#[derive(Schema)] value type Data = { number: i53, yes: bool, bytes: bytes, text: string, unit: (), list: List<Option<string>>, map: Map<string, i53>, pair: (f64, u64) }\n#[derive(Schema)] enum Event { Empty, Data(Data) }\nfn encode(x: Event, inout out: List<u8>) { json.encode(x, out) }",
    );
    clean(&d);
    assert_eq!(t.derives[&decl(&t, "Data")], vec!["Schema"]);
    for member in [
        "Clock",
        "Dir",
        "HttpClient",
        "Scope",
        "Handle<Scope>",
        "Frozen<i53>",
        "[]u8",
        "fn()",
        "Map<i53, string>",
        "HashMap<string, i53>",
        "Object",
    ] {
        let (_, d) = checked(&format!(
            "object type Object = {{ n: i53 }}\n#[derive(Schema)] value type Bad = {{ payload: {member} }}"
        ));
        has(&d, "E_MISSING_BOUND");
        assert!(
            d.items
                .iter()
                .any(|d| d.message.contains("payload") && d.message.contains("Schema")),
            "{:?}",
            d.items
        );
    }
    has(
        &checked("#[derive(Schema)] object type Bad = { n: i53 }").1,
        "E_MISSING_BOUND",
    );
    has(
        &checked("fn bad(x: Clock, inout out: List<u8>) { json.encode(x, out) }").1,
        "E_MISSING_BOUND",
    );
}

#[test]
fn revised_builtins_check_collection_bounds_capabilities_and_helpers() {
    errors(
        r#"test "library" {
 let caps = Caps.fake()
 let _ = caps.env.get("HOME")
 caps.random.seed_for_test(42)
 let _ = caps.fs.read_dir("data")
 let _ = caps.net.https_origin("https://example.test")
 let _ = [1].fold(0, |sum, n| sum + n)
 [1].each(|n| ())
 let _ = [1].zip([2])
 let _ = [1].enumerate().take(1).skip(0)
 let _ = "ab".to_upper().pad_end(4, " ").replace("A", "a")
 let n: u64 = 42
 let _ = n.popcount()
 let _ = n.wrapping_mul(2)
 let f: f64 = 1.0
 let _ = f.fma(2.0, 3.0).to_fixed(2)
 let map = HashMap.from_entries([("a", 1)], CollisionPolicy.Reject).unwrap()
 for entry in map { entry }
 let set = HashSet.from_list([1], CollisionPolicy.KeepFirst).unwrap()
 for n in set { n }
 }"#,
        &[],
    );
    for collection in ["Map", "HashMap"] {
        has(
            &checked(&format!(
                "fn bad() {{ let map: {collection}<f64, i53> = {collection}.empty() }}"
            ))
            .1,
            "E_MISSING_BOUND",
        );
    }
    for collection in ["Set", "HashSet"] {
        has(
            &checked(&format!(
                "fn bad() {{ let set: {collection}<f64> = {collection}.empty() }}"
            ))
            .1,
            "E_MISSING_BOUND",
        );
    }
    errors("fn bad() { let _ = Caps.fake() }", &["E_FORGED_CAPABILITY"]);
}
