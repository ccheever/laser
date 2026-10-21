use super::review_tests::parsed;
use super::*;
use crate::{builtins, heap::Payload, value::*};

// LANE-STUB: the new prelude is checked in the checker lane; exercise its runtime here.
fn reports(source: &str) -> Vec<TestReport> {
    run_tests(&[parsed(source)], &Tables::default(), None)
}
fn passes(source: &str) {
    for report in reports(source) {
        assert_eq!(
            report.status, "passed",
            "{}: {:?}",
            report.name, report.message
        );
    }
}
#[test]
fn collection_helpers_collision_policies_and_insertion_order() {
    passes(
        r#"
test "helpers" {
    let xs = [3, 1, 2]
    assert xs.fold(10, |a, b| a + b) == 16
    assert xs.find(|x| x == 1).unwrap() == 1
    assert xs.take(2) == [3, 1]
    assert xs.skip(2) == [2]
    assert xs.zip([4, 5]) == [(3, 4), (1, 5)]
    assert xs.enumerate() == [(0 as size, 3), (1 as size, 1), (2 as size, 2)]
    let m = HashMap.from_entries([("z", 1), ("a", 2), ("z", 3)], CollisionPolicy.KeepLast).unwrap()
    assert m.entries() == [("z", 3), ("a", 2)]
    let s = HashSet.from_list([3, 1, 3, 2], CollisionPolicy.KeepFirst).unwrap()
    assert s.to_list() == [3, 1, 2]
    assert Map.from_entries([(1, 2), (1, 3)], CollisionPolicy.Reject).is_err()
    assert Set.from_list([2, 1, 2], CollisionPolicy.KeepLast).unwrap().to_list() == [1, 2]
    assert Patch.Set(None).is_set()
    assert Patch.Set(9).apply(4) == 9
    let patch = Patch.Unchanged
    assert patch.apply(4) == 4
}
"#,
    );
}
#[test]
fn unicode_padding_case_fixed_rounding_and_bits() {
    passes(
        r#"
test "text" {
    assert "😀".pad_start(4, "ab") == "aba😀"
    assert "😀".pad_end(4, "ab") == "😀aba"
    assert "wide".pad_end(1, "x") == "wide"
    assert "a".pad_end(4, "") == "a"
    assert "Straße".to_upper() == "STRASSE"
    assert "Ä".to_lower() == "ä"
    assert "ababa".replace("ab", "x") == "xxa"
    assert 2.5.to_fixed(0) == "2"
    assert 3.5.to_fixed(0) == "4"
    assert 2.675.to_fixed(2) == "2.67"
    assert 1.0.fma(2.0, 3.0) == 5.0
    assert (-1).popcount() == 64 as u32
    assert 0.clz() == 64 as u32
    assert 8.ctz() == 3 as u32
    assert (0 as u64).wrapping_sub(1 as u64).wrapping_add(1 as u64) == 0 as u64
}
"#,
    );
}
#[test]
fn fake_random_env_and_filesystem_authority() {
    passes(
        r#"
test "caps" {
    let caps = Caps.fake()
    let first = caps.random.u64()
    caps.random.seed_for_test(0 as u64)
    assert first == caps.random.u64()
    assert first.to_string() == "16294208416658607535"
    caps.env.set("KEY", "value")
    assert caps.env.get("KEY").unwrap() == "value"
    assert caps.env.get("missing").is_none()
    caps.fs.seed("/base/sub/file", b"data")
    let root = caps.fs.write_dir("/base").unwrap()
    assert root.read("sub/file").unwrap() == b"data"
    let sub = root.sub("sub").unwrap()
    assert sub.read("../sub/file").is_err()
    assert root.read("../../base/sub/file").is_err()
    assert root.read_only().write("new", b"x").is_err()
    assert root.write("new", b"x").is_ok()
    assert root.list().unwrap() == ["new", "sub"]
    assert root.metadata("new").unwrap().size == 1 as size
    assert root.sub("sub").unwrap().read_only().sub(".").unwrap().write("file", b"x").is_err()
}
"#,
    );
}
#[test]
fn origins_requests_and_write_outcomes() {
    passes(
        r#"
test "http" {
    let caps = Caps.fake()
    assert caps.net.https_origin("http://host").is_err()
    assert caps.net.https_origin("https://host/").is_err()
    assert caps.net.https_origin("https://user@host").is_err()
    let client = caps.net.https_origin("https://host:443").unwrap()
    assert client.origin() == "https://host:443"
    caps.net.respond(200, b"read")
    let read = await client.get("/read")
    assert read.unwrap().body == b"read"
    caps.net.respond(201, b"written")
    let write = await client.post("/write", b"body")
    assert write.unwrap().status == 201
    let requests = caps.net.requests()
    assert requests[1].method == "POST"
    assert requests[1].origin == "https://host:443"
    assert requests[1].path == "/write"
    assert requests[1].body == b"body"
    caps.net.fail(NetError.Refused)
    let failed = await client.delete("/write")
    match failed { Err(OpError.Failed(NetError.Refused)) => {}, _ => { assert false } }
}
"#,
    );
}
#[test]
fn unresolved_accept_resolve_transfer_and_census() {
    passes(
        r#"
test "obligations" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    caps.net.lose_acknowledgement()
    let outcome = await client.put("/write", b"body")
    match outcome {
        Err(OpError.Unknown(u)) => {
            assert u.recovery_id().id == "0:0"
            trace_census("unresolved")
            u.accept(Uncertainty.Accepted("test policy"))
        },
        _ => { assert false },
    }
    using resolver = Resolver.new()
    caps.net.lose_acknowledgement()
    let outcome = await client.delete("/write")
    match outcome { Err(OpError.Unknown(u)) => { assert u.transfer(resolver.handle()).is_ok() }, _ => { assert false } }
    assert resolver.pending() == 1 as size
    caps.net.resolve_as(Resolution.Committed)
    let answers = await resolver.drain()
    assert answers.unwrap() == [Resolution.Committed]
    assert resolver.pending() == 0 as size
    caps.net.lose_acknowledgement()
    let outcome = await client.post("/write", b"body")
    caps.net.resolve_as(Resolution.NotCommitted)
    match outcome {
        Err(OpError.Unknown(u)) => { let answer = await u.resolve(StatusQuery.Ask)
            assert answer.unwrap() == Resolution.NotCommitted },
        _ => { assert false },
    }
}
"#,
    );
}
#[test]
fn obligations_cannot_close_drop_or_resolve_without_script() {
    for (action, code) in [
        ("u.close()", "E_RESOURCE_UNCLOSED"),
        ("()", "E_RESOURCE_UNCLOSED"),
        ("await u.resolve(StatusQuery.Ask)", "E_ASYNC_STALLED"),
    ] {
        let source = format!(
            r#"test "obligation" {{
            let caps = Caps.fake()
            let client = caps.net.https_origin("https://host").unwrap()
            caps.net.lose_acknowledgement()
            let outcome = await client.post("/", b"body")
            match outcome {{ Err(OpError.Unknown(u)) => {{ {action} }}, _ => () }}
        }}"#
        );
        let report = reports(&source).remove(0);
        assert!(
            report.message.as_ref().is_some_and(|m| m.contains(code)),
            "{report:?}"
        );
    }
}
#[test]
fn assertion_values_are_captured_without_repeating_calls() {
    let report = reports(
        r#"
object type Counter = { n: i53 }
fn next(c: Counter) -> i53 { c.n += 1
    c.n }
test "capture" { let c = Counter {n: 0}
    let a = [1, 2]
    let b = next(c)
    assert a.len() == b + 2 }
"#,
    )
    .remove(0);
    let trap = report
        .trace
        .iter()
        .find(|r| r.get("kind").and_then(Json::as_str) == Some("trap"))
        .unwrap();
    let text = trap.get("subexpressions").unwrap().to_string_compact();
    assert!(text.contains("a.len()"), "{text}");
    assert!(text.contains("b + 2"), "{text}");
    assert!(text.contains("\"text\":\"b\""), "{text}");
    assert!(report.message.unwrap().contains("subexpressions"));
}
#[test]
fn refinement_constructors_and_contract_entry_exit_snapshots() {
    passes(
        r#"
type Positive = i53 where self > 0
type UserId = i53 as newtype
fn bump(inout n: i53) -> i53 requires n >= 0 ensures result == old(n) + 1 {
    n += 1
    n
}
test "contracts" {
    assert Positive.try_new(0).is_none()
    assert Positive.new(3).inner() == 3
    assert UserId.new(0).inner() == 0
    let mut n = 4
    assert bump(n) == 5
}
"#,
    );
    for (source, code) in [
        (
            "type Positive = i53 where self > 0\ntest \"bad\" { Positive.new(0) }",
            "E_REFINEMENT",
        ),
        (
            "fn bad(n: i53) -> i53 requires n > 0 {n}\ntest \"bad\" {bad(0)}",
            "E_CONTRACT",
        ),
        (
            "fn bad(n: i53) -> i53 ensures result > n {n}\ntest \"bad\" {bad(1)}",
            "E_CONTRACT",
        ),
    ] {
        assert!(reports(source)[0].message.as_ref().unwrap().contains(code));
    }
}
#[test]
fn timer_deadline_and_scope_waits() {
    passes(
        r#"
test "timer" {
    let caps = Caps.fake()
    using scope = Scope.new()
    let timer = caps.clock.timer(5)
    let t = scope.spawn(async { let answer = await timer.wait()
        assert answer.is_ok() })
    await yield_now()
    caps.clock.advance(5)
    let done = await scope.drain()
    assert done.is_ok()
    scope.deadline(caps.clock, 10)
    caps.clock.advance(10)
    let cancelled = await scope.run_until_cancelled()
    assert cancelled.is_err()
    t.close()
}
"#,
    );
}
#[test]
fn record_update_preserves_fields_and_allocates_a_new_object() {
    let program = Arc::new(Program::new(&[], &Tables::default()));
    let mut scheduler = Scheduler::new(World::default());
    let task = scheduler
        .spawn_root(Box::new(move |cx| {
            let mut e = Evaluator::new(program, cx);
            let base = e.cx.world_mut().heap.object(
                laser_sema::DefId(7),
                vec![("a".into(), Value::int(1)), ("b".into(), Value::int(2))],
            );
            let copy = match e.record_update(base.clone(), vec![("a".into(), Value::int(3))]) {
                Ok(v) => v,
                Err(_) => panic!("update failed"),
            };
            assert_ne!(base.reference(), copy.reference());
            let Payload::Object(Value::Record { fields, .. }) =
                &e.cx.world().heap.get(copy.reference().unwrap())?.payload
            else {
                panic!()
            };
            assert_eq!(
                fields,
                &vec![("a".into(), Value::int(3)), ("b".into(), Value::int(2))]
            );
            Ok(Value::Unit)
        }))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().is_ok());
}
#[test]
fn json_limits_and_numbers_preserve_exact_lexemes() {
    let mut world = World::default();
    let limits = builtins::invoke(&mut world, 0, "json.limits", &mut []).unwrap();
    let text = b"[9007199254740993,1.2300e+04,-0,1e999]";
    let parsed = builtins::invoke(
        &mut world,
        0,
        "json.parse",
        &mut [Value::Bytes(text.to_vec().into()), limits],
    )
    .unwrap();
    let Value::Enum { payload, .. } = parsed else {
        panic!()
    };
    let mut args = [payload[0].clone(), Value::List(vec![])];
    builtins::invoke(&mut world, 0, "json.print", &mut args).unwrap();
    let Value::List(out) = &args[1] else { panic!() };
    assert_eq!(
        out.iter()
            .map(|v| v.as_int().unwrap() as u8)
            .collect::<Vec<_>>(),
        text
    );
    assert_eq!(builtins::json::exact_integer("1.2300e+04"), Some(12300));
    assert_eq!(builtins::json::exact_integer("1.2"), None);
}
