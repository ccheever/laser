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

#[test]
fn discarded_arm_rewrites_apply_and_check() {
    for source in [
        "fn work() { if true { Some(1) } else { Some(2) } }",
        "fn work() { match true { true => Some(1), false => Some(2) } }",
        "fn work() { Some(1)\n 42 }",
    ] {
        let (_, d) = checked(source);
        let mut edits = d
            .items
            .iter()
            .filter(|d| d.code == "E_RESULT_DISCARDED")
            .flat_map(|d| d.rewrite.as_ref().unwrap().edits.clone())
            .collect::<Vec<_>>();
        assert!(!edits.is_empty());
        edits.sort_by_key(|e| std::cmp::Reverse(e.span.start));
        let mut fixed = source.to_string();
        for edit in edits {
            fixed.replace_range(edit.span.start as usize..edit.span.end as usize, &edit.text);
        }
        clean(&checked(&fixed).1);
    }
    let (_, d) = checked("fn bad() { match true { true => Some(1), false => () } }");
    has(&d, "E_RESULT_DISCARDED");
    has(&d, "E_TYPE_MISMATCH");
}

#[test]
fn record_update_hook_borrows_base_checks_fields_and_requires_clone_only_when_omitted() {
    // LANE-STUB: invoke the same checker entry point the syntax arm will call.
    for form in [Form::Value, Form::Object, Form::Frozen] {
        let b = B::default();
        let record = b.record(
            "Pair",
            Some(form),
            vec![b.field("n", "i53"), b.field("rows", "List<i53>")],
        );
        let mut diags = Diagnostics::new();
        let mut c = crate::check::Checker::new(&mut diags);
        c.declare(&record, c.module);
        c.signature(&record, false);
        let def = c.items[&record.id];
        let ty = Ty::adt(def, vec![]);
        let local = c.bind(&b.ident("base"), DefKind::Local, ty.clone(), false, None);
        let base = b.name("base");
        let update = b.rec("Pair", vec![("n", b.int(2))]);
        let ExprKind::Record { fields, .. } = &update.kind else {
            unreachable!()
        };
        assert_eq!(c.record_update(&update, &base, fields, None), ty);
        assert_eq!(c.tables.record_updates[&update.id], def);
        assert!(!c.tables.moves.contains(&base.id));
        assert!(!c.flow.moved.contains(&local));
        clean(c.diags);
        let bad = b.rec(
            "Pair",
            vec![
                ("n", b.expr(ExprKind::Lit(Lit::Bool(true)))),
                ("absent", b.int(0)),
            ],
        );
        let ExprKind::Record { fields, .. } = &bad.kind else {
            unreachable!()
        };
        c.record_update(&bad, &base, fields, None);
        has(c.diags, "E_TYPE_MISMATCH");
        has(c.diags, "E_UNKNOWN_FIELD");
    }
    let b = B::default();
    let record = b.record(
        "Owner",
        Some(Form::Value),
        vec![b.field("n", "i53"), b.field("scope", "Scope")],
    );
    let mut diags = Diagnostics::new();
    let mut c = crate::check::Checker::new(&mut diags);
    c.declare(&record, c.module);
    c.signature(&record, false);
    let ty = Ty::adt(c.items[&record.id], vec![]);
    c.bind(&b.ident("base"), DefKind::Local, ty, false, None);
    let update = b.rec("Owner", vec![("n", b.int(2))]);
    let ExprKind::Record { fields, .. } = &update.kind else {
        unreachable!()
    };
    c.record_update(&update, &b.name("base"), fields, None);
    assert!(c.diags.items.iter().any(|d| d.code == "E_MISSING_BOUND"
        && d.message.contains("scope")
        && d.message.contains("Clone")));
    c.diags.items.clear();
    let update = b.rec("Owner", vec![("scope", b.call("Scope.new", vec![]))]);
    let ExprKind::Record { fields, .. } = &update.kind else {
        unreachable!()
    };
    c.record_update(&update, &b.name("base"), fields, None);
    clean(c.diags);
}

#[test]
fn obligations_cannot_be_erased_by_projection_or_collection_helpers() {
    for source in [
        "fn bad(own r: Result<Receipt, OpError<NetError>>) { let _ = r.ok() }",
        "fn bad(own r: Result<Receipt, OpError<NetError>>) { let _ = r.unwrap() }",
        "fn bad(own xs: List<Unresolved>) { let mut ys = xs\n ys.clear() }",
        "fn bad(own xs: List<(string, Unresolved)>) { let _ = Map.from_entries(xs, CollisionPolicy.KeepLast) }",
    ] {
        has(&checked(source).1, "E_RESOURCE_UNCLOSED");
    }
    let (_, d) = checked(
        "fn bad(own u: Unresolved) { let e: OpError<NetError> = OpError.Unknown(u)\n let _ = e.clone() }",
    );
    has(&d, "E_MISSING_BOUND");
}

#[test]
fn declarations_validate_collection_keys_and_schema_payload_names() {
    for ty in [
        "Map<f64, i53>",
        "HashMap<f64, i53>",
        "Set<f64>",
        "HashSet<f64>",
    ] {
        has(
            &checked(&format!("fn bad(x: {ty}) {{}}")).1,
            "E_MISSING_BOUND",
        );
    }
    let (_, d) = checked("#[derive(Schema)] enum Bad { One { callback: fn() }, Two(Clock) }");
    assert!(
        d.items
            .iter()
            .any(|d| d.code == "E_MISSING_BOUND" && d.message.contains("One.callback"))
    );
    assert!(
        d.items
            .iter()
            .any(|d| d.code == "E_MISSING_BOUND" && d.message.contains("Two.0"))
    );
}

#[test]
fn nominal_noncopyable_representations_transfer_ownership() {
    errors(
        "type Rows = List<i53> as newtype\nfn good() -> List<i53> { let xs = [1]\n let wrapped = Rows.new(xs)\n wrapped.inner() }",
        &[],
    );
    has(&checked("type Rows = List<i53> as newtype\nfn bad() { let xs = [1]\n let wrapped = Rows.new(xs)\n let _ = xs.len() }").1, "E_USE_AFTER_MOVE");
    for source in [
        "object type State = { n: i53 }\ntype Bad = State where self.n > 0",
        "type Bad = Clock where true",
        "object type State = { n: i53 }\nvalue type Nested = { state: State }\ntype Bad = Nested where true",
    ] {
        has(&checked(source).1, "E_TYPE_MISMATCH");
    }
}

#[test]
fn divergence_hints_cover_checker_rust_priors() {
    for (name, id) in [
        ("Vec", "D020"),
        ("String", "D021"),
        ("str", "D021"),
        ("usize", "D022"),
        ("Rc", "D024"),
        ("Arc", "D024"),
    ] {
        let (_, d) = checked(&format!("fn bad(x: {name}) {{}}"));
        assert!(
            d.items
                .iter()
                .any(|d| d.code == "E_UNRESOLVED_NAME"
                    && d.related.iter().any(|r| r.note.contains(id))),
            "{name}: {:?}",
            d.items
        );
    }
    let (_, d) = checked("fn bad() { println(\"hi\") }");
    assert!(
        d.items
            .iter()
            .any(|d| d.related.iter().any(|r| r.note.contains("D008")))
    );
    let (_, d) = checked("fn bad(own u: Unresolved) {}");
    assert!(
        d.items
            .iter()
            .any(|d| d.related.iter().any(|r| r.note.contains("D028")))
    );
    let (_, d) = checked("fn bad() { let n: i32 = 2147483648 }");
    assert!(
        d.items
            .iter()
            .any(|d| d.code == "E_TYPE_MISMATCH"
                && d.related.iter().any(|r| r.note.contains("D026")))
    )
}

#[test]
fn callback_reassignment_keeps_only_live_borrow_origins() {
    errors(
        "fn good(f: fn() -> size) -> fn() -> size { let mut g = f\n g = || 0\n g }",
        &[],
    );
    let (_, d) = checked(
        "fn bad(f: fn() -> size, flag: bool) -> fn() -> size { let mut g = f\n if flag { g = || 0 }\n g }",
    );
    has(&d, "E_VIEW_STORED");
}

#[test]
fn new_capability_and_scope_signatures_compose() {
    errors(
        r#"test "caps" {
 let caps = Caps.fake()
 using scope = Scope.new()
 scope.deadline(caps.clock, 100)
 let _ = await scope.drain()
 let _ = await scope.run_until_cancelled()
 let timer = caps.clock.timer(10)
 let _ = await timer.wait()
 let dir = caps.fs.write_dir("data").unwrap()
 let same = dir
 let _ = same.metadata("file")
 let _ = dir.read_only().list()
 let client = caps.net.https_origin("https://example.test").unwrap()
 let copy = client
 let _ = copy.origin()
 let _ = client.origin()
 }"#,
        &[],
    );
}

#[test]
fn hashed_collections_keep_move_and_index_place_rules() {
    errors(
        "fn good(inout m: HashMap<string, i53>) -> i53 { m[\"key\"] = 2\n m[\"key\"] }",
        &[],
    );
    for ty in ["HashMap<string, i53>", "HashSet<i53>"] {
        has(
            &checked(&format!(
                "fn bad(own xs: {ty}) {{ let ys = xs\n let _ = xs.len() }}"
            ))
            .1,
            "E_USE_AFTER_MOVE",
        );
    }
    errors(
        "fn good(xs: HashSet<i53>) -> HashSet<i53> { xs.clone() }",
        &[],
    );
}

#[test]
fn nominal_type_names_cannot_forge_values_or_bypass_refinements() {
    errors(
        "type Id = u64 as newtype\nfn bad() -> Id { Id }",
        &["E_NOT_CALLABLE"],
    );
    errors(
        "type Positive = i53 where self > 0\nfn bad() -> Positive { Positive }",
        &["E_NOT_CALLABLE"],
    );
}

#[test]
fn assertions_cannot_consume_entry_or_exit_owners() {
    has(
        &checked("fn bad(own xs: List<i53>) requires { let gone = xs\n true } {} ").1,
        "E_MOVE_OUT_OF_PLACE",
    );
    has(
        &checked(
            "fn bad(own xs: List<i53>) -> List<i53> ensures { let gone = result\n true } { xs }",
        )
        .1,
        "E_MOVE_OUT_OF_PLACE",
    );
    has(
        &checked("fn bad(inout xs: List<i53>) requires { xs.push(1)\n true } {} ").1,
        "E_ASSIGN_IMMUTABLE",
    );
}

#[test]
fn iteration_cannot_copy_and_discharge_an_element_owner() {
    has(&checked("fn bad(own xs: List<Unresolved>) -> List<Unresolved> { for u in xs { u.accept(Uncertainty.Accepted { reason: \"policy\" }) }\n xs }").1, "E_MOVE_OUT_OF_PLACE");
}
