use super::review_tests::{checked, unchecked};
use super::*;
use crate::{builtins, heap::Payload, value::*};

fn reports(source: &str) -> Vec<TestReport> {
    let (files, tables) = checked(source);
    run_tests(&files, &tables, None)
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
    let clear: Patch<Option<i53>> = Patch.Set(None)
    assert clear.is_set()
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
    match write { Ok(receipt) => { assert receipt.status == 201 },
        Err(OpError.Unknown(u)) => {u.accept(Uncertainty.Accepted("unexpected"))
            assert false},
        Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false} }
    let requests = caps.net.requests()
    assert requests[1].method == "POST"
    assert requests[1].origin == "https://host:443"
    assert requests[1].path == "/write"
    assert requests[1].body == b"body"
    caps.net.fail(NetError.Refused)
    let failed = await client.delete("/write")
    match failed { Ok(_) => {assert false},
        Err(OpError.Unknown(u)) => {u.accept(Uncertainty.Accepted("unexpected"))
            assert false},
        Err(OpError.Failed(err)) => {assert err == NetError.Refused},
        Err(OpError.Cancelled) => {assert false} }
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
        Ok(_) => { assert false }, Err(OpError.Failed(_)) => { assert false }, Err(OpError.Cancelled) => { assert false },
    }
    using resolver = Resolver.new()
    caps.net.lose_acknowledgement()
    let transferred = await client.delete("/write")
    match transferred { Err(OpError.Unknown(u)) => { match u.transfer(resolver.handle()) { Ok(_) => {}, Err(refused) => { refused.accept(Uncertainty.Accepted("refused"))
        assert false } } }, Ok(_) => { assert false }, Err(OpError.Failed(_)) => { assert false }, Err(OpError.Cancelled) => { assert false } }
    assert resolver.pending() == 1 as size
    caps.net.resolve_as(Resolution.Committed)
    let answers = await resolver.drain()
    assert answers.unwrap() == [Resolution.Committed]
    assert resolver.pending() == 0 as size
    caps.net.lose_acknowledgement()
    let resolved = await client.post("/write", b"body")
    caps.net.resolve_as(Resolution.NotCommitted)
    match resolved {
        Err(OpError.Unknown(u)) => { let answer = await u.resolve(StatusQuery.Ask)
            match answer {Ok(resolution) => {assert resolution == Resolution.NotCommitted},
                Err(again) => {again.accept(Uncertainty.Accepted("unexpected"))
                    assert false}} },
        Ok(_) => { assert false }, Err(OpError.Failed(_)) => { assert false }, Err(OpError.Cancelled) => { assert false },
    }
}
"#,
    );
}
#[test]
fn obligations_cannot_close_drop_or_resolve_without_script() {
    // Defensive runtime enforcement still traps if static rejection is bypassed.
    for action in ["u.close()", "()"] {
        let source = format!(
            r#"test "obligation" {{
            let caps = Caps.fake()
            let client = caps.net.https_origin("https://host").unwrap()
            caps.net.lose_acknowledgement()
            let outcome = await client.post("/", b"body")
            match outcome {{ Err(OpError.Unknown(u)) => {{ {action} }},
                Ok(_) => (), Err(OpError.Failed(_)) => (), Err(OpError.Cancelled) => () }}
        }}"#
        );
        let (files, tables) = unchecked(&source, &["E_RESOURCE_UNCLOSED"]);
        let report = run_tests(&files, &tables, None).remove(0);
        assert!(
            report
                .message
                .as_ref()
                .is_some_and(|m| m.contains("E_RESOURCE_UNCLOSED")),
            "{report:?}"
        );
    }
    let report = reports(
        r#"
test "unscripted resolve" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    caps.net.lose_acknowledgement()
    let outcome = await client.post("/", b"body")
    match outcome {Err(OpError.Unknown(u)) => {
        let answer = await u.resolve(StatusQuery.Ask)
        match answer {Ok(_) => (), Err(again) => again.accept(Uncertainty.Accepted("cancelled"))}
    }, Ok(_) => (), Err(OpError.Failed(_)) => (), Err(OpError.Cancelled) => ()}
}
"#,
    )
    .remove(0);
    assert!(
        report
            .message
            .as_ref()
            .is_some_and(|m| m.contains("E_ASYNC_STALLED")),
        "{report:?}"
    );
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
    let b = size.try_from(next(c)).unwrap()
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
    let t = scope.spawn(async { let timer = caps.clock.timer(5)
        let answer = await timer.wait()
        assert answer.is_ok() })
    let _ = await yield_now()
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
            let copy = match e.record_update(
                laser_sema::DefId(7),
                base.clone(),
                vec![("a".into(), Value::int(3))],
            ) {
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
    let text = br#" { "n": [9007199254740993,1.2300e+04,-0,1e999], "s": "\u0061\/" } "#;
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
    let mut args = [payload[0].clone(), Value::List((vec![]).into())];
    builtins::invoke(&mut world, 0, "json.print", &mut args).unwrap();
    let Value::List(out) = &args[1] else { panic!() };
    assert_eq!(
        out.iter()
            .map(|v| v.as_int().unwrap() as u8)
            .collect::<Vec<_>>(),
        // The lane contract requires compact output and minimal string escapes.
        br#"{"n":[9007199254740993,1.2300e+04,-0,1e999],"s":"a/"}"#
    );
    assert_eq!(builtins::json::exact_integer("1.2300e+04"), Some(12300));
    assert_eq!(builtins::json::exact_integer("1.2"), None);
}

#[test]
fn submitted_write_cancellation_preserves_the_obligation_and_retires_late() {
    let (mut scheduler, root) = super::lifecycle_tests::amended_scheduler(
        r#"
test "cancel write" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    using scope = Scope.new()
    let t = scope.spawn(async {
        let outcome = await client.post("/write", b"body")
        match outcome { Err(OpError.Unknown(u)) => {u.accept(Uncertainty.Accepted("cancelled waiter"))}, Ok(_) => {assert false}, Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false} }
    })
    let _ = await yield_now()
    t.cancel()
    let drained = await scope.drain()
    assert drained.is_ok()
    assert caps.net.requests().len() == 1 as size
    caps.net.respond(200, b"late")
    t.close()
}
"#,
    );
    scheduler.run_until_idle().unwrap();
    assert!(
        scheduler.result(root).unwrap().is_ok(),
        "{:?}",
        scheduler.world().failure
    );
    assert!(scheduler.world().obligations.is_empty());
    assert!(
        scheduler
            .world()
            .trace
            .records
            .iter()
            .any(|r| r.get("kind").and_then(Json::as_str) == Some("retire"))
    );
}
#[test]
fn cancellation_before_submission_certifies_noncommitment() {
    passes(
        r#"
test "not submitted" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    using scope = Scope.new()
    let t = scope.spawn(async {
        let outcome = await client.put("/write", b"body")
        match outcome { Err(OpError.Cancelled) => {}, Ok(_) => {assert false},
            Err(OpError.Failed(_)) => {assert false},
            Err(OpError.Unknown(u)) => {u.accept(Uncertainty.Accepted("unexpected"))
                assert false} }
    })
    t.cancel()
    let drained = await scope.drain()
    assert drained.is_ok()
    assert caps.net.requests().is_empty()
    t.close()
}
"#,
    );
}
#[test]
fn refused_transfer_keeps_ownership_and_resolver_close_names_pending() {
    // A closed resolver refuses the transfer and the obligation comes back as
    // `Err(self)`, so the caller stays accountable on the checked path (P25).
    let outcomes = reports(
        r#"
test "refused transfer" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    let resolver = Resolver.new()
    let handle = resolver.handle()
    resolver.close()
    caps.net.lose_acknowledgement()
    let outcome = await client.delete("/")
    match outcome { Err(OpError.Unknown(u)) => {
        match u.transfer(handle) {
            Err(again) => { again.accept(Uncertainty.Accepted("closed resolver")) },
            Ok(_) => { assert false },
        }
    }, Ok(_) => {assert false}, Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false} }
}
"#,
    );
    assert_eq!(outcomes[0].status, "passed", "{:?}", outcomes[0].message);

    let report=reports(r#"
test "pending close" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    let resolver = Resolver.new()
    caps.net.lose_acknowledgement()
    let outcome = await client.delete("/")
    match outcome { Err(OpError.Unknown(u)) => { match u.transfer(resolver.handle()) { Ok(_) => {}, Err(refused) => { refused.accept(Uncertainty.Accepted("refused"))
        assert false } } }, Ok(_) => {assert false}, Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false} }
    resolver.close()
}
"#).remove(0);
    assert!(
        report
            .message
            .unwrap()
            .contains("resolver has 1 pending obligations")
    );
}
#[test]
fn cancelled_resolve_returns_the_same_owner_and_fifo_drain() {
    passes(
        r#"
test "resolution ownership" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    using resolver = Resolver.new()
    let resolver_handle = resolver.handle()
    using scope = Scope.new()
    caps.net.lose_acknowledgement()
    let t = scope.spawn(async {
        let outcome = await client.post("/", b"x")
        match outcome { Err(OpError.Unknown(u)) => {
            let id = u.recovery_id()
            let answer = await u.resolve(StatusQuery.Ask)
            match answer {Err(again) => {
                assert again.recovery_id() == id
                match again.transfer(resolver_handle) { Ok(_) => {}, Err(refused) => { refused.accept(Uncertainty.Accepted("refused"))
        assert false } }
            }, Ok(_) => {assert false}}
        }, Ok(_) => {assert false}, Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false} }
    })
    let _ = await yield_now()
    t.cancel()
    let done = await scope.drain()
    assert done.is_ok()
    caps.net.lose_acknowledgement()
    let second = await client.put("/", b"x")
    match second {Err(OpError.Unknown(u)) => {match u.transfer(resolver.handle()) { Ok(_) => {}, Err(refused) => { refused.accept(Uncertainty.Accepted("refused"))
        assert false } }}, Ok(_) => {assert false}, Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false}}
    caps.net.resolve_as(Resolution.NotCommitted)
    caps.net.resolve_as(Resolution.Committed)
    let answers = await resolver.drain()
    assert answers.unwrap() == [Resolution.NotCommitted, Resolution.Committed]
    t.close()
}
"#,
    );
}
#[test]
fn stable_sort_each_and_hash_structural_keys() {
    passes(
        r#"
#[derive(Hash)] value type Row = { key: i53, n: i53 }
object type Counter = {n: i53}
test "helpers" {
    let mut xs = [Row {key: 2, n: 0}, Row {key: 1, n: 1}, Row {key: 2, n: 2}]
    xs.sort_by(|a, b| a.key.cmp(b.key))
    assert xs.map(|x| x.n) == [1, 0, 2]
    let c = Counter {n: 0}
    xs.each(|x| {c.n += x.n})
    assert c.n == 3
    let mut m = HashMap.empty()
    let key = Frozen.new(Row {key: 2, n: 0})
    let _ = m.insert(key, 7)
    assert m.get(Frozen.new(Row {key: 2, n: 0})).unwrap() == 7
    assert m[key] == 7
}
"#,
    );
}
#[test]
fn async_contracts_old_objects_and_short_circuit_capture() {
    passes(
        r#"
object type Counter = {n: i53}
async fn bump(c: Counter) -> i53 ensures result == old(c).n + 1 {
    let _ = await yield_now()
    c.n += 1
    c.n
}
test "old object" {
    let c = Counter {n: 3}
    let bumped = await bump(c)
    assert bumped == 4
}
"#,
    );
    let report = reports(
        r#"
object type Counter = {n: i53}
fn once(c: Counter) -> bool {c.n += 1
    c.n < 2}
test "only once" {let c = Counter {n: 0}
    assert once(c) && c.n == 0 && once(c)}
"#,
    )
    .remove(0);
    let trap = report
        .trace
        .iter()
        .find(|r| r.get("kind").and_then(Json::as_str) == Some("trap"))
        .unwrap();
    let values = trap.get("subexpressions").unwrap().to_string_compact();
    assert_eq!(
        values.matches("\"text\":\"once(c)\"").count(),
        1,
        "{values}"
    );
}
#[test]
fn schema_round_trip_refinement_ingress_and_limits() {
    passes(
        r#"
#[derive(Schema)] value type Row = { name: string, n: i53, data: bytes }
type Positive = i53 where self > 0
test "schema" {
    let limits = json.limits()
    let row = Row {name: "hello", n: 7, data: b"xyz"}
    let mut out = List.empty()
    json.encode(row, out)
    let decoded = json.decode<Row>(out, limits)
    assert decoded.unwrap() == row
    let v = json.to_value(row)
    assert json.from_value<Row>(v).unwrap() == row
    assert json.decode<i53>(b"1.5", limits).is_err()
    assert json.decode<i53>(b"9007199254740993", limits).is_err()
    assert json.decode<Row>(b"{}", limits).is_err()
    let map = json.decode<Map<string, i53>>(b"{\"x\": 1}", limits).unwrap()
    assert map.get("x").unwrap() == 1
    let n = Number.from_i53(7)
    assert n.to_i53().unwrap() == 7
    assert n.to_f64() == 7.0
    region r {let in_region = json.decode_in<Row>(r, out, limits)
        assert promote(in_region.unwrap()) == row}
}
"#,
    );
    let report=reports("#[derive(Schema)] type Positive = i53 where self > 0\ntest \"ingress\" {let _ = json.decode<Positive>(b\"0\", json.limits())}").remove(0);
    assert!(
        report
            .message
            .as_ref()
            .is_some_and(|m| m.contains("E_REFINEMENT")),
        "{report:?}"
    );
}

#[test]
fn queued_lost_ack_is_reserved_for_a_write_and_deadlines_cancel_children() {
    passes(
        r#"
test "write script" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    caps.net.lose_acknowledgement()
    caps.net.respond(200, b"read")
    let read = await client.get("/")
    assert read.unwrap().body == b"read"
    let write = await client.delete("/")
    match write {Err(OpError.Unknown(u)) => {u.accept(Uncertainty.Accepted("test"))}, Ok(_) => {assert false}, Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false}}
    using scope = Scope.new()
    let t = scope.spawn(async {let wait = await caps.clock.sleep(100)
        assert wait.is_err()})
    let _ = await yield_now()
    scope.deadline(caps.clock, 10)
    caps.clock.advance(10)
    let done = await scope.drain()
    assert done.is_ok()
    assert caps.clock.now() == 10
    t.close()
}
"#,
    );
}
#[test]
fn timer_close_cancels_parked_wait_and_submitted_receipt_survives_cancel() {
    let mut scheduler = Scheduler::new(World::default());
    scheduler.world_mut().fresh_caps(false);
    let cap = Value::Cap(CapRef {
        set: 0,
        kind: CapKind::Clock,
    });
    let timer = builtins::invoke(
        scheduler.world_mut(),
        0,
        "clock.timer",
        &mut [cap, Value::int(5)],
    )
    .unwrap();
    let wait =
        builtins::invoke(scheduler.world_mut(), 0, "timer.wait", &mut [timer.clone()]).unwrap();
    let program = Arc::new(Program::new(&[], &Tables::default()));
    let task = scheduler
        .spawn_root(Box::new(move |cx| {
            Evaluator::new(program, cx).run_future(wait)
        }))
        .unwrap();
    scheduler.step(task).unwrap();
    builtins::invoke(scheduler.world_mut(), 0, "timer.close", &mut [timer]).unwrap();
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().as_ref().unwrap().is_err());
    passes(
        r#"
test "known commitment" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    using scope = Scope.new()
    let t = scope.spawn(async {let reply = await client.post("/", b"body")
        match reply {Ok(receipt) => {assert receipt.status == 200},
            Err(OpError.Unknown(u)) => {u.accept(Uncertainty.Accepted("unexpected"))
                assert false},
            Err(OpError.Failed(_)) => {assert false}, Err(OpError.Cancelled) => {assert false}}})
    let _ = await yield_now()
    caps.net.respond(200, b"done")
    t.cancel()
    let done = await scope.drain()
    assert done.is_ok()
    t.close()
}
"#,
    );
}

#[test]
fn resolution_answers_follow_wait_order_instead_of_task_identity() {
    passes(
        r#"
async fn resolve_answer(own outcome: Result<Receipt, OpError<NetError>>, pause: bool) -> Resolution {
    match outcome {
        Err(OpError.Unknown(u)) => {
            if pause { let _ = await yield_now() }
            let answer = await u.resolve(StatusQuery.Ask)
            match answer { Ok(resolution) => resolution,
                Err(again) => { again.accept(Uncertainty.Accepted("unexpected cancellation"))
                    unreachable() } }
        },
        Ok(_) => unreachable(), Err(OpError.Failed(_)) => unreachable(), Err(OpError.Cancelled) => unreachable(),
    }
}
test "resolution order" {
    let caps = Caps.fake()
    let client = caps.net.https_origin("https://host").unwrap()
    caps.net.lose_acknowledgement()
    let first = await client.post("/", b"1")
    caps.net.lose_acknowledgement()
    let second = await client.post("/", b"2")
    using scope = Scope.new()
    let t1 = scope.spawn(resolve_answer(first, true))
    let t2 = scope.spawn(resolve_answer(second, false))
    let _ = await yield_now()
    let _ = await yield_now()
    caps.net.resolve_as(Resolution.NotCommitted)
    caps.net.resolve_as(Resolution.Committed)
    let first_answer = await t1.join()
    let second_answer = await t2.join()
    assert first_answer.unwrap() == Resolution.Committed
    assert second_answer.unwrap() == Resolution.NotCommitted
}
"#,
    );
}

#[test]
fn checked_schema_arrays_and_sets_use_the_declared_mapping() {
    passes(
        r#"
test "codec shapes" {
    let numbers = json.decode<[2]i53>(b"[1,2]", json.limits()).unwrap()
    let mut out = List.empty()
    json.encode(numbers, out)
    assert out == [91,49,44,50,93]
    let set = json.decode<HashSet<i53>>(b"[3,1,2]", json.limits()).unwrap()
    assert set.to_list() == [3,1,2]
}
"#,
    );
}

#[test]
fn sort_by_comparison_work_is_bounded() {
    passes(include_str!(
        "../../../../tests/native/build9_pilot_sort_budget_unsupported.lsr"
    ));
}
