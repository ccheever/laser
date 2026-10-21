use super::review_tests::{checked, parsed};
use super::*;
use crate::{heap::Payload, sched::TaskState, value::*};

pub(super) fn source_scheduler(source: &str) -> (Scheduler, u64) {
    let (mut files, tables) = checked(source);
    scheduler_for(files.remove(0), tables)
}

pub(super) fn unchecked_scheduler(source: &str, expected: &[&str]) -> (Scheduler, u64) {
    let file = parsed(source);
    let mut diags = Diagnostics::new();
    laser_sema::check_package(std::slice::from_ref(&file), &mut diags);
    let mut codes: Vec<_> = diags
        .items
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.code)
        .collect();
    codes.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(
        codes, expected,
        "unchecked fixture diagnostics: {:?}",
        diags.items
    );
    assert!(
        !expected.is_empty(),
        "accepted fixtures must use source_scheduler"
    );
    scheduler_for(file, Tables::default())
}

fn scheduler_for(file: laser_syntax::ast::File, tables: Tables) -> (Scheduler, u64) {
    let program = Arc::new(Program::new(&[file], &tables));
    let block = program.tests[0].1.clone();
    let mut scheduler = Scheduler::new(World::default());
    let task = scheduler
        .spawn_root(Box::new(move |cx| {
            Evaluator::new(program, cx).run_block(&block)
        }))
        .unwrap();
    (scheduler, task)
}

#[test]
fn census_sees_running_and_parked_frames_then_releases_them() {
    let (mut scheduler, task) = source_scheduler(
        r#"
object type Boxed = { n: i53 }
test "frames" {
    let local = Boxed { n: 1 }
    trace_census("running")
    await yield_now()
    assert local.n == 1
}
"#,
    );
    scheduler.step(task).unwrap();
    let record = &scheduler.world().schedule.tasks[&task];
    assert!(!record.frames.is_empty());
    let place = record
        .frames
        .iter()
        .flatten()
        .find_map(|f| f.get("local"))
        .unwrap();
    let object = scheduler
        .world()
        .heap
        .read(place)
        .unwrap()
        .reference()
        .unwrap();
    let parked = scheduler.world().census();
    let running = scheduler
        .world()
        .trace
        .records
        .iter()
        .find(|r| r.get("label").and_then(Json::as_str) == Some("running"))
        .unwrap();
    assert_eq!(running.get("reachable"), parked.get("reachable"));
    assert!(
        scheduler
            .world()
            .retention(&Value::Object(object))
            .get("reachable")
            .is_some()
    );
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.world().schedule.tasks[&task].frames.is_empty());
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
fn nested_await_keeps_operands_in_world() {
    let (mut scheduler, task) = unchecked_scheduler(
        r#"
object type Boxed = { n: i53 }
test "operands" {
    let pair = [Boxed { n: 7 }, await async { await yield_now()
        Boxed { n: 8 } }]
    assert pair[0].n == 7
    assert pair[1].n == 8
}
"#,
        &["E_UNSUPPORTED"],
    );
    scheduler.step(task).unwrap();
    assert!(
        scheduler.world().schedule.tasks[&task]
            .operands
            .iter()
            .any(|v| matches!(v, Value::Object(_)))
    );
    assert_eq!(
        scheduler
            .world()
            .census()
            .get("unreachable_cycles")
            .and_then(Json::as_i64),
        Some(0)
    );
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().is_ok());
    assert!(scheduler.world().schedule.tasks[&task].operands.is_empty());
}

#[test]
fn cancelled_fetch_pending_roots_are_only_buffer_and_fenced_token() {
    let (mut scheduler, root) = amended_scheduler(
        r#"
object type Boxed = { n: i53 }
test "pending" {
    let caps = Caps.fake()
    let net = caps.net
    using scope = Scope.new()
    let app = Boxed { n: 7 }
    let task = scope.spawn(async {
        let copy = app
        let response = await net.https_origin("https://fake.invalid").unwrap().get("/buffer")
        assert response.is_err()
    })
    await yield_now()
    task.close()
    trace_notify(1, "close returned")
    await yield_now()
    trace_census("pending")
    net.respond(200, b"late")
    trace_census("drained")
}
"#,
    );
    scheduler.run_until_idle().unwrap();
    assert!(
        scheduler.result(root).unwrap().is_ok(),
        "{:?}",
        scheduler.result(root)
    );
    let trace = &scheduler.world().trace.records;
    let census = trace
        .iter()
        .find(|j| j.get("label").and_then(Json::as_str) == Some("pending"))
        .unwrap();
    assert_eq!(census.get("pending_ops").and_then(Json::as_i64), Some(1));
    assert_eq!(
        census.get("pending_retained"),
        Some(&Json::Array(vec!["buffer".into(), "token".into()]))
    );
    let op = scheduler.world().operations.values().next().unwrap();
    assert!(op.detached && op.retired);
    let notify = trace
        .iter()
        .position(|j| j.get("kind").and_then(Json::as_str) == Some("notify"))
        .unwrap();
    let end = trace
        .iter()
        .position(|j| {
            j.get("action").and_then(Json::as_str) == Some("end")
                && j.get("id").and_then(Json::as_i64) == Some(1)
        })
        .unwrap();
    assert!(notify < end, "close must return before child cleanup runs");
    assert!(
        trace
            .iter()
            .any(|j| j.get("kind").and_then(Json::as_str) == Some("retire"))
    );
    assert_eq!(
        scheduler
            .world()
            .census()
            .get("pending_ops")
            .and_then(Json::as_i64),
        Some(0)
    );
}

#[test]
fn cancellation_detaches_without_waiting_for_host_completion() {
    let mut world = World::default();
    world.fresh_caps(false);
    let cap = CapRef {
        set: 0,
        kind: CapKind::Net,
    };
    let mut scheduler = Scheduler::new(world);
    let task = scheduler
        .spawn_root(Box::new(move |cx| cx.fetch(cap, Value::Unit, vec![])))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    scheduler.world_mut().cancel(0, task);
    let op = scheduler.world().operations.values().next().unwrap();
    assert!(op.detached && !op.retired && op.scope.is_none());
    assert!(matches!(
        scheduler.world().heap.get(op.token).unwrap().payload,
        Payload::CompletionToken { fenced: true }
    ));
    scheduler.run_until_idle().unwrap();
    assert_eq!(scheduler.result(task), Some(&Ok(Value::cancelled(true))));
    assert_eq!(scheduler.world().caps[0].pending.len(), 1);
}

#[test]
fn interrupted_join_leaves_target_open_for_scope_drain() {
    let (mut scheduler, root) = unchecked_scheduler(
        r#"
test "join cancellation" {
    using scope = Scope.new()
    let target = scope.spawn(async { await yield_now()
        await yield_now()
        7 })
    let future = target.join()
    using joiner = scope.spawn(async { let result = await future
        assert result.is_err() })
    await yield_now()
    joiner.cancel()
    await yield_now()
}
"#,
        &["E_UNSUPPORTED"],
    );
    scheduler.step(root).unwrap();
    scheduler.step(1).unwrap();
    scheduler.step(2).unwrap();
    scheduler.step(root).unwrap();
    scheduler.step(2).unwrap();
    let target = &scheduler.world().schedule.tasks[&1];
    assert!(!matches!(target.state, TaskState::Done(_)));
    assert!(scheduler.world().is_open(target.resource));
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(root).unwrap().is_ok());
    assert!(matches!(
        scheduler.world().schedule.tasks[&1].state,
        TaskState::Done(_)
    ));
}

#[test]
fn runner_reports_but_accepts_unreachable_cycles() {
    let definitions = r#"
object type Node = { callback: fn() -> () }
fn leak() {
    let node = Node { callback: || {} }
    node.callback = || { node.callback() }
}
"#;
    let (files, tables) = checked(&format!(
        "{definitions}\ntest \"cycle\" {{ leak() }}\nfn main(caps: Caps) {{ leak() }}"
    ));
    let report = run_tests(&files, &tables, None).remove(0);
    assert_eq!(report.status, "passed");
    assert!(report.message.is_none());
    assert!(report.trace.iter().any(|r| {
        r.get("unreachable_cycles")
            .and_then(Json::as_i64)
            .is_some_and(|n| n > 0)
    }));
    let mut diags = Diagnostics::new();
    let report = run_main(&files, &tables, &mut diags);
    assert_eq!(report.status, "ok");
    assert!(!diags.has_errors());
}

const REFUSING_RESOURCE: &str = r#"
resource Refuser { fn close(own self) -> Result<(), string> }
impl Refuser { fn close(own self) -> Result<(), string> { Err("refused") } }
"#;

#[test]
fn refusing_close_leaves_resource_open_and_owner_readable() {
    let (mut scheduler, task) = unchecked_scheduler(
        &format!(
            r#"{REFUSING_RESOURCE}
test "refusal" {{
    let r = Refuser {{}}
    let handle = r.handle()
    let outcome = r.close()
    assert outcome.is_err()
    assert handle.is_open()
    let again = r.close()
    assert again.is_err()
}}
"#
        ),
        &["E_USE_AFTER_MOVE"],
    );
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().is_ok());
    let resource = scheduler
        .world()
        .heap
        .slots
        .iter()
        .find_map(|slot| match &slot.payload {
            Payload::Resource(r) if r.task.is_none() => Some(r),
            _ => None,
        })
        .unwrap();
    assert!(!resource.closed);
}

#[test]
fn cleanup_refusal_traps_on_normal_return_break_and_existing_error() {
    for (signature, body, expected) in [
        ("i53", "9", "9"),
        ("i53", "return 9", "9"),
        ("i53", "loop { using r = Refuser {}\n break 7 }", "7"),
        ("Result<(), string>", "return Err(\"original\")", "original"),
        ("Result<(), string>", "Err(\"implicit\")", "implicit"),
    ] {
        let using = if body.starts_with("loop") {
            ""
        } else {
            "using r = Refuser {}"
        };
        let source = format!(
            r#"{REFUSING_RESOURCE}
fn f() -> {signature} {{ {using}
    {body} }}
test "cleanup refusal" {{ f()
    trace_notify(1, "must not run") }}
"#
        );
        let (mut scheduler, task) = source_scheduler(&source);
        scheduler.run_until_idle().unwrap();
        assert_eq!(
            scheduler.result(task).unwrap().as_ref().unwrap_err().code,
            "E_RESOURCE_UNCLOSED"
        );
        assert!(!scheduler.world().valid);
        assert!(
            !scheduler
                .world()
                .roots
                .keys()
                .any(|key| key.starts_with("refused_cleanup:"))
        );
        let trace = &scheduler.world().trace.records;
        assert!(
            !trace
                .iter()
                .any(|j| j.get("kind").and_then(Json::as_str) == Some("notify"))
        );
        let failure = trace
            .iter()
            .find(|j| j.get("phase").and_then(Json::as_str) == Some("cleanup"))
            .unwrap();
        assert!(
            failure
                .get("message")
                .and_then(Json::as_str)
                .unwrap()
                .contains("refused")
        );
        assert!(
            failure
                .get("propagating")
                .and_then(Json::as_str)
                .unwrap()
                .contains(expected)
        );
    }
}

#[test]
fn hole_runs_orderly_cleanup_and_wakes_joiner() {
    let (mut scheduler, task) = source_scheduler(
        r#"
resource Marker { fn close(own self) }
impl Marker { fn close(own self) { trace_notify(1, "closed") } }
fn hole() -> () todo
test "hole cleanup" {
    using scope = Scope.new()
    let child = scope.spawn(async { using marker = Marker {}
        hole() })
    let outcome = await child.join()
}
"#,
    );
    scheduler.run_until_idle().unwrap();
    assert_eq!(
        scheduler.result(task).unwrap().as_ref().unwrap_err().code,
        "E_HOLE_REACHED"
    );
    assert!(scheduler.world().valid);
    assert!(
        scheduler
            .world()
            .trace
            .records
            .iter()
            .any(|j| j.get("kind").and_then(Json::as_str) == Some("notify"))
    );
}

#[test]
fn cleanup_trap_propagates_and_prevents_caller_reentry() {
    let (mut scheduler, task) = source_scheduler(
        r#"
resource Broken { fn close(own self) }
impl Broken { fn close(own self) { assert false } }
fn returned() -> i53 { using r = Broken {}
    return 9 }
test "trap in cleanup" { returned()
    trace_notify(1, "must not run") }
"#,
    );
    scheduler.run_until_idle().unwrap();
    assert_eq!(
        scheduler.result(task).unwrap().as_ref().unwrap_err().code,
        "E_ASSERT_FAILED"
    );
    assert!(
        !scheduler
            .world()
            .trace
            .records
            .iter()
            .any(|j| j.get("kind").and_then(Json::as_str) == Some("notify"))
    );
    assert!(!scheduler.world().valid);
    assert_eq!(
        scheduler.world().failure.as_ref().unwrap().code,
        "E_ASSERT_FAILED"
    );
    assert!(
        scheduler
            .world()
            .trace
            .records
            .iter()
            .any(|j| j.get("phase").and_then(Json::as_str) == Some("cleanup"))
    );
}

#[test]
fn parked_task_cancellation_releases_app_before_pending_io_retires() {
    let (mut scheduler, task) = amended_scheduler(
        r#"
object type App = { n: i53 }
test "retention baseline" {
    let app = App { n: 7 }
    let caps = Caps.fake()
    let reply = await caps.net.https_origin("https://fake.invalid").unwrap().get("/pending")
    assert reply.is_err()
    assert app.n == 7
}
"#,
    );
    scheduler.step(task).unwrap();
    assert!(
        scheduler
            .world()
            .census()
            .get("reachable")
            .and_then(Json::as_i64)
            .unwrap()
            > 2
    );
    scheduler.world_mut().cancel(0, task);
    scheduler.run_until_idle().unwrap();
    assert_eq!(
        scheduler
            .world()
            .census()
            .get("reachable")
            .and_then(Json::as_i64),
        Some(2)
    );
    let op = *scheduler.world().operations.keys().next().unwrap();
    scheduler.world_mut().complete(op, Value::ok(Value::Unit));
    let census = scheduler.world().census();
    assert_eq!(census.get("reachable").and_then(Json::as_i64), Some(0));
    assert_eq!(
        census.get("unreachable_cycles").and_then(Json::as_i64),
        Some(0)
    );
}

#[test]
fn temporary_assignment_target_is_rooted_across_await() {
    let (mut scheduler, task) = unchecked_scheduler(
        r#"
object type App = { n: i53 }
fn make() -> App { App { n: 1 } }
test "place operand" {
    make().n = await async { await yield_now()
        9 }
}
"#,
        &["E_UNSUPPORTED"],
    );
    scheduler.step(task).unwrap();
    assert_eq!(
        scheduler.world().schedule.tasks[&task].place_operands.len(),
        1
    );
    assert!(
        scheduler
            .world()
            .census()
            .get("reachable")
            .and_then(Json::as_i64)
            .unwrap()
            >= 2
    );
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).unwrap().is_ok());
    assert!(
        scheduler.world().schedule.tasks[&task]
            .place_operands
            .is_empty()
    );
}

// LANE-STUB: new prelude calls use unchecked AST until the checker lane supplies signatures.
pub(super) fn amended_scheduler(source: &str) -> (Scheduler, u64) {
    scheduler_for(parsed(source), Tables::default())
}
