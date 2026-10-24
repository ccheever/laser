use super::{lifecycle_tests::source_scheduler, review_tests::checked, *};

fn passes(source: &str) {
    let (files, tables) = checked(source);
    let reports = run_tests(&files, &tables, None);
    assert!(!reports.is_empty());
    for report in reports {
        assert_eq!(
            report.status, "passed",
            "{}: {:?}",
            report.name, report.message
        );
    }
}

#[test]
fn object_clone_copies_identity_and_respects_lent_field_access() {
    passes(
        r#"
object type Rows = { xs: List<i53>, n: i53 }
fn edit(inout xs: List<i53>, callback: fn() -> () ! {alloc, trap}) { callback() }
test "handle clone" {
    let a = Rows { xs: [1], n: 1 }
    let b = a.clone()
    assert b == a
    b.n = 9
    assert a.n == 9
    edit(a.xs, || { assert a.clone() == a })
}
"#,
    );
    let (files, tables) = checked(
        r#"
object type Rows = { xs: List<i53> }
fn edit(inout xs: List<i53>, callback: fn() -> () ! {alloc, trap}) { callback() }
test "clone cannot read lent field" {
    let a = Rows { xs: [1] }
    edit(a.xs, || { let b = a.clone()
        let copied = b.xs.clone() })
}
"#,
    );
    let report = run_tests(&files, &tables, None).remove(0);
    assert!(report.message.unwrap().contains("E_ACCESS_CONFLICT"));
}

#[test]
fn projections_read_only_the_selected_field_after_moves_and_loans() {
    passes(
        r#"
value type Pair = { a: List<i53>, b: List<i53> }
value type Inner = { xs: List<i53>, n: i53 }
object type Outer = { inner: Inner }
fn edit(inout xs: List<i53>, callback: fn() -> () ! {alloc, trap}) { callback()
    xs.push(9) }
test "partial move" {
    let p = Pair { a: [1], b: [2] }
    let a = p.a
    assert p.b[0] == 2
    assert a[0] == 1
}
test "disjoint nested field" {
    let o = Outer { inner: Inner { xs: [1], n: 7 } }
    edit(o.inner.xs, || { assert o.inner.n == 7 })
    assert o.inner.xs.len() == 2
}
"#,
    );
}

#[test]
fn byte_views_support_index_and_iteration() {
    passes(
        r#"
fn first(xs: []u8) -> u8 { xs[0] }
fn sum(xs: []u8) -> i53 {
    let mut total = 0
    for x in xs { total += x as i53 }
    total
}
test "byte view" {
    assert first(b"abc") == 97
    assert sum(b"abc") == 294
    assert sum(b"") == 0
}
"#,
    );
}

#[test]
fn float_try_from_requires_integral_finite_in_range_values() {
    passes(
        r#"
test "float conversion" {
    assert i8.try_from(42.9) == None
    assert i8.try_from(-42.9) == None
    assert i8.try_from(127.9) == None
    assert i8.try_from(-128.9) == None
    assert i8.try_from(42.0) == Some(42)
    assert i8.try_from((-42.9).ceil()) == Some(-42)
    assert i8.try_from(42.9.floor()) == Some(42)
    assert i8.try_from(128.0) == None
    assert u8.try_from(-0.9) == None
    assert u8.try_from(-1.0) == None
    assert i64.try_from(9223372036854775808.0) == None
    assert u64.try_from(18446744073709551616.0) == None
    assert i53.try_from(0.0 / 0.0) == None
    assert i53.try_from(1.0 / 0.0) == None
    assert i53.try_from(-1.0 / 0.0) == None
}
"#,
    );
}

#[test]
fn explicit_close_preserves_result_and_async_suspension() {
    passes(
        r#"
resource Sync { fn close(own self) -> Result<(), string> }
impl Sync { fn close(own self) -> Result<(), string> { Ok(()) } }
object type Counter = { n: i53 }
resource Async { counter: Counter, async fn close(own self) -> Result<(), string> }
impl Async { async fn close(own self) -> Result<(), string> {
    self.counter.n += 1
    let _ = await yield_now()
    Ok(())
} }
test "sync close shape" {
    let r = Sync {}
    assert r.close() == Ok(())
}
test "async close shape" {
    let counter = Counter { n: 0 }
    let r = Async { counter }
    let h = r.handle()
    let future = r.close()
    assert counter.n == 0
    assert h.is_open()
    let result = await future
    assert result == Ok(())
    assert counter.n == 1
    assert !h.is_open()
    let direct = Async { counter }
    let direct_result = await direct.close()
    assert direct_result == Ok(())
    assert counter.n == 2
}
"#,
    );
}

#[test]
fn outstanding_join_keeps_task_result_after_scope_close() {
    passes(
        r#"
test "join after scope close" {
    let scope = Scope.new()
    let task = scope.spawn(async { 7 })
    let future = task.join()
    scope.close()
    let result = await future
    assert result == Ok(7)
}
"#,
    );
}

#[test]
fn task_close_does_not_replace_late_body_outcome() {
    for body in [
        "7",
        "let result: Result<(), Cancelled> = Err(Cancelled)\n result",
    ] {
        let source = format!(
            r#"
test "detached result" {{
    using scope = Scope.new()
    let task = scope.spawn(async {{ let _ = await yield_now()
        {body} }})
    task.close()
    let _ = await yield_now()
}}
"#
        );
        let (mut scheduler, root) = source_scheduler(&source);
        scheduler.run_until_idle().unwrap();
        assert!(scheduler.result(root).unwrap().is_ok());
        let expected = if body == "7" {
            Value::int(7)
        } else {
            Value::cancelled(false)
        };
        assert_eq!(scheduler.result(1), Some(&Ok(expected)));
    }
}

#[test]
fn negative_pattern_magnitudes_never_overflow_or_wrap_to_a_match() {
    passes(
        r#"
test "negative patterns" {
    let normal = match -7 { -7 => true, _ => false }
    assert normal
}
"#,
    );
    // The checker rejects magnitudes outside the scrutinee's type; the
    // evaluator must still never overflow or wrap on such a pattern.
    let (mut scheduler, task) = super::lifecycle_tests::unchecked_scheduler(
        r#"
test "negative patterns" {
    let min = match 0 { -170141183460469231731687303715884105728 => true, _ => false }
    let outside = match 1 { -340282366920938463463374607431768211455 => true, _ => false }
    assert !min
    assert !outside
}
"#,
        &["E_TYPE_MISMATCH", "E_TYPE_MISMATCH"],
    );
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().is_ok());
}

#[test]
fn reset_retirements_do_not_consume_the_next_generations_script() {
    use crate::session::{Completion, Session};
    let (files, tables) = checked(
        r#"
test "fetch" {
    let caps = Caps.fake()
    let response = await caps.net.https_origin("https://fake.invalid").unwrap().get("/buffer")
    assert response.unwrap().status == 200
}
"#,
    );
    let program = Arc::new(Program::new(&files, &tables));
    let block = program.tests[0].1.clone();
    let mut session = Session::new();
    session.trace_on = true;
    let old = session
        .evaluate(program.clone(), block.clone(), &[], None)
        .unwrap();
    assert_eq!(
        session
            .outcome(old)
            .unwrap()
            .get("status")
            .and_then(Json::as_str),
        Some("pending")
    );
    session.reset();
    session.install_net(vec![Completion::Response {
        status: 200,
        body: b"new".to_vec(),
    }]);
    let new = session.evaluate(program, block, &[], None).unwrap();
    assert_eq!(
        session
            .outcome(new)
            .unwrap()
            .get("status")
            .and_then(Json::as_str),
        Some("done")
    );
    assert_eq!(
        session
            .world()
            .census()
            .get("pending_ops")
            .and_then(Json::as_i64),
        Some(0)
    );
    let retired: Vec<_> = session
        .world()
        .trace
        .records
        .iter()
        .filter(|r| r.get("outcome").and_then(Json::as_str) == Some("completed-after-reset"))
        .collect();
    assert_eq!(retired.len(), 1);
    assert_eq!(retired[0].get("generation").and_then(Json::as_i64), Some(0));
}

#[test]
fn automatic_async_cleanup_awaits_and_keeps_return_values_rooted() {
    let (mut scheduler, task) = source_scheduler(
        r#"
object type Boxed = { n: i53 }
resource Async { async fn close(own self) }
impl Async { async fn close(own self) { let _ = await yield_now() } }
async fn returned() -> Boxed { using r = Async {}
    return Boxed { n: 9 } }
test "async cleanup" {
    let result = await returned()
    assert result.n == 9
}
"#,
    );
    scheduler.step(task).unwrap();
    assert!(
        scheduler.world().schedule.tasks[&task]
            .operands
            .iter()
            .any(|v| matches!(v, Value::Object(_)))
    );
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().is_ok());
    assert_eq!(
        scheduler
            .world()
            .census()
            .get("reachable")
            .and_then(Json::as_i64),
        Some(0)
    );
}

#[test]
fn outstanding_join_roots_its_object_result_until_consumed() {
    let (mut scheduler, root) = source_scheduler(
        r#"
object type Boxed = { n: i53 }
test "join retention" {
    let scope = Scope.new()
    let task = scope.spawn(async { Boxed { n: 7 } })
    let future = task.join()
    scope.close()
    let _ = await yield_now()
    let outcome = await future
    assert outcome.unwrap().n == 7
}
"#,
    );
    scheduler.step(root).unwrap();
    scheduler.step(1).unwrap();
    scheduler.step(root).unwrap();
    let object = scheduler
        .result(1)
        .unwrap()
        .as_ref()
        .unwrap()
        .reference()
        .unwrap();
    let task = &scheduler.world().schedule.tasks[&root];
    let place = task
        .frames
        .iter()
        .flatten()
        .find_map(|f| f.get("future"))
        .unwrap();
    let future = scheduler.world().heap.read(place).unwrap();
    let retained = scheduler.world().retention(&future);
    assert!(
        retained
            .get("objects")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o.get("id").and_then(Json::as_i64) == Some(object.index as i64))
    );
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(root).unwrap().is_ok());
    assert_eq!(
        scheduler
            .world()
            .census()
            .get("reachable")
            .and_then(Json::as_i64),
        Some(0)
    );
}

#[test]
fn cancelled_join_does_not_close_a_target_that_finished_before_delivery() {
    // Sema currently rejects the captured join future as a resource owner;
    // the runtime must still distinguish a cancelled wait from a delivered result.
    let (mut scheduler, root) = super::lifecycle_tests::unchecked_scheduler(
        r#"
test "cancelled completed join" {
    using scope = Scope.new()
    let target = scope.spawn(async { let _ = await yield_now()
        7 })
    let future = target.join()
    using joiner = scope.spawn(async {
        let result = await future
        assert result.is_err()
    })
    let _ = await yield_now()
}
"#,
        &["E_UNSUPPORTED"],
    );
    scheduler.step(root).unwrap();
    scheduler.step(1).unwrap();
    scheduler.step(2).unwrap();
    scheduler.step(1).unwrap();
    assert_eq!(scheduler.result(1), Some(&Ok(Value::int(7))));
    scheduler.world_mut().cancel(root, 2);
    scheduler.step(2).unwrap();
    let target = scheduler.world().schedule.tasks[&1].resource;
    assert!(scheduler.world().is_open(target));
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(root).unwrap().is_ok());
    assert_eq!(scheduler.result(1), Some(&Ok(Value::int(7))));
    assert!(!scheduler.world().is_open(target));
}
