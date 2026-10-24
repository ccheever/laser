use super::*;
use crate::{
    heap::Payload,
    place::{Place, Projection, ReservationKind},
};

fn note(cx: &mut TaskContext, text: &str) {
    let task = cx.task;
    cx.world_mut()
        .trace
        .emit(task, "notify", [("label", text.into())]);
}
fn labels(world: &World) -> Vec<String> {
    world
        .trace
        .records
        .iter()
        .filter_map(|j| j.get("label").and_then(Json::as_str).map(str::to_owned))
        .collect()
}
fn net(world: &mut World) -> CapRef {
    let Value::Record { fields, .. } = world.fresh_caps(false) else {
        panic!()
    };
    let Value::Cap(cap) = fields[1].1 else {
        panic!()
    };
    cap
}

#[test]
fn baton_interleaves_and_trace_replays() {
    fn run() -> String {
        let mut scheduler = Scheduler::new(World::default());
        scheduler
            .spawn_root(Box::new(|cx| {
                note(cx, "a1");
                cx.yield_now()?;
                note(cx, "a2");
                Ok(Value::Unit)
            }))
            .unwrap();
        scheduler
            .spawn_root(Box::new(|cx| {
                note(cx, "b1");
                cx.yield_now()?;
                note(cx, "b2");
                Ok(Value::Unit)
            }))
            .unwrap();
        scheduler.run_until_idle().unwrap();
        assert_eq!(labels(scheduler.world()), ["a1", "b1", "a2", "b2"]);
        scheduler.world().trace.lines()
    }
    assert_eq!(run(), run());
}

#[test]
#[should_panic(expected = "task panic during shutdown")]
fn shutdown_propagates_task_panics() {
    let mut scheduler = Scheduler::new(World::default());
    let task = scheduler
        .spawn_root(Box::new(|cx| {
            assert!(cx.yield_now().is_err());
            panic!("task panic during shutdown");
        }))
        .unwrap();
    scheduler.step(task).unwrap();
    drop(scheduler);
}

#[test]
fn fetch_waits_for_response_and_cancellation_is_an_await_result() {
    let mut world = World::default();
    let cap = net(&mut world);
    let mut scheduler = Scheduler::new(world);
    let task = scheduler
        .spawn_root(Box::new(move |cx| {
            cx.fetch(cap, Value::string("secret URL"), vec![])
        }))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).is_none());
    scheduler
        .world_mut()
        .respond(cap, Value::ok(Value::int(204)));
    assert!(scheduler.result(task).is_none());
    scheduler.run_until_idle().unwrap();
    assert_eq!(
        scheduler.result(task),
        Some(&Ok(Value::ok(Value::int(204))))
    );
    assert!(!scheduler.world().trace.lines().contains("secret URL"));

    let task = scheduler
        .spawn_root(Box::new(move |cx| cx.fetch(cap, Value::Unit, vec![])))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    scheduler.world_mut().cancel(0, task);
    scheduler.run_until_idle().unwrap();
    assert_eq!(scheduler.result(task), Some(&Ok(Value::cancelled(true))));
}

#[test]
fn scope_close_cancels_all_then_joins_in_spawn_order_and_retires_io() {
    let mut world = World::default();
    let cap = net(&mut world);
    let scope = world.open_resource(0, DefId(1), vec![], true);
    let mut scheduler = Scheduler::new(world);
    let a = scheduler
        .world_mut()
        .spawn(
            0,
            Some(scope),
            vec![],
            Box::new(move |cx| {
                let result = cx.fetch(cap, Value::Unit, vec![])?;
                assert_eq!(result, Value::cancelled(true));
                note(cx, "a cancelled");
                Ok(Value::Unit)
            }),
        )
        .unwrap();
    let b = scheduler
        .world_mut()
        .spawn(
            0,
            Some(scope),
            vec![],
            Box::new(|cx| {
                cx.suspend(
                    Wait::Join {
                        task: 999,
                        drain: false,
                    },
                    vec![],
                )?;
                note(cx, "b cancelled");
                Ok(Value::Unit)
            }),
        )
        .unwrap();
    scheduler.run_until_idle().unwrap();
    let closer = scheduler
        .spawn_root(Box::new(move |cx| {
            cx.close_resource(scope, vec![])?;
            note(cx, "closed");
            Ok(Value::Unit)
        }))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(closer).unwrap().is_ok());
    assert_eq!(
        labels(scheduler.world()),
        ["a cancelled", "b cancelled", "closed"]
    );
    assert!(!scheduler.world().is_open(scope));
    scheduler
        .world_mut()
        .respond(cap, Value::ok(Value::int(200)));
    assert_eq!(
        labels(scheduler.world()),
        ["a cancelled", "b cancelled", "closed"]
    );
    assert!(
        scheduler
            .world()
            .trace
            .records
            .iter()
            .any(|j| j.get("kind").and_then(Json::as_str) == Some("retire"))
    );
    let cancels: Vec<_> = scheduler
        .world()
        .trace
        .records
        .iter()
        .filter(|j| j.get("action").and_then(Json::as_str) == Some("cancel"))
        .map(|j| j.get("id").and_then(Json::as_i64).unwrap())
        .collect();
    assert_eq!(cancels, [a as i64, b as i64]);
    assert_eq!(
        scheduler.world_mut().closed_result(0, scope),
        Value::closed()
    );
}

#[test]
fn timers_and_cancelled_yield_are_deterministic() {
    let mut world = World::default();
    let cap = CapRef {
        set: net(&mut world).set,
        kind: CapKind::Clock,
    };
    let mut scheduler = Scheduler::new(world);
    let task = scheduler
        .spawn_root(Box::new(move |cx| cx.sleep(cap, 10, vec![])))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    scheduler.world_mut().advance(cap.set, 9).unwrap();
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(task).is_none());
    scheduler.world_mut().advance(cap.set, 1).unwrap();
    scheduler.run_until_idle().unwrap();
    assert_eq!(scheduler.result(task), Some(&Ok(Value::ok(Value::Unit))));
    let task = scheduler.spawn_root(Box::new(|cx| cx.yield_now())).unwrap();
    scheduler.world_mut().cancel(0, task);
    scheduler.run_until_idle().unwrap();
    assert_eq!(scheduler.result(task), Some(&Ok(Value::cancelled(false))));
}

#[test]
fn aliases_cannot_mutate_a_reserved_collection() {
    let mut world = World::default();
    let object = world.heap.object(
        DefId(0),
        vec![("rows".into(), Value::List((vec![]).into()))],
    );
    let place = Place {
        root: object.reference().unwrap(),
        path: vec![Projection::Field("rows".into())],
        readonly: false,
        loans: vec![],
        read_scopes: vec![],
        range: None,
    };
    let guard = world.reserve(&place, ReservationKind::Read);
    assert_eq!(
        world
            .write(&place, Value::List((vec![Value::int(1)]).into()), true)
            .unwrap_err()
            .code,
        "E_ACCESS_CONFLICT"
    );
    world.release(guard);
    let guard = world.reserve(&place, ReservationKind::Iteration);
    assert_eq!(
        world
            .write(&place, Value::List((vec![Value::int(1)]).into()), true)
            .unwrap_err()
            .code,
        "E_ITER_INVALIDATED"
    );
    world.release(guard);
    world
        .write(&place, Value::List((vec![]).into()), true)
        .unwrap();
}

#[test]
fn trap_invalidates_shared_domain_and_fences_entry() {
    let mut scheduler = Scheduler::new(World::default());
    let task = scheduler
        .spawn_root(Box::new(|_| Err(Trap::new("E_ASSERT_FAILED", "bad"))))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert_eq!(
        scheduler.result(task).unwrap().as_ref().unwrap_err().code,
        "E_ASSERT_FAILED"
    );
    assert_eq!(scheduler.step(task).unwrap_err().code, "E_DOMAIN_INVALID");
    assert!(
        scheduler
            .world()
            .trace
            .records
            .iter()
            .any(|j| j.get("kind").and_then(Json::as_str) == Some("domain"))
    );
    assert!(
        !scheduler
            .world()
            .heap
            .slots
            .iter()
            .any(|s| matches!(s.payload, Payload::Cell(_)))
    );
}

#[test]
fn cancellation_wins_over_a_completion_that_has_not_been_delivered() {
    let mut world = World::default();
    let cap = net(&mut world);
    let mut scheduler = Scheduler::new(world);
    let task = scheduler
        .spawn_root(Box::new(move |cx| cx.fetch(cap, Value::Unit, vec![])))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    scheduler
        .world_mut()
        .respond(cap, Value::ok(Value::int(200)));
    scheduler.world_mut().cancel(0, task);
    scheduler.run_until_idle().unwrap();
    assert_eq!(scheduler.result(task), Some(&Ok(Value::cancelled(true))));
}

#[test]
fn scope_retains_unjoined_results_and_close_releases_them() {
    let mut world = World::default();
    let scope = world.open_resource(0, DefId(1), vec![], true);
    world.roots.insert("scope".into(), Value::Resource(scope));
    let mut scheduler = Scheduler::new(world);
    let task = scheduler
        .world_mut()
        .spawn(
            0,
            Some(scope),
            vec![],
            Box::new(|cx| Ok(cx.world_mut().heap.object(DefId(2), vec![]))),
        )
        .unwrap();
    scheduler.run_until_idle().unwrap();
    let object = scheduler
        .result(task)
        .unwrap()
        .as_ref()
        .unwrap()
        .reference()
        .unwrap();
    let report = scheduler.world().retention(&Value::Resource(scope));
    assert!(
        report
            .get("objects")
            .and_then(Json::as_array)
            .unwrap()
            .iter()
            .any(|j| j.get("id").and_then(Json::as_i64) == Some(object.index as i64))
    );
    scheduler
        .spawn_root(Box::new(move |cx| {
            cx.close_resource(scope, vec![])?;
            Ok(Value::Unit)
        }))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    let report = scheduler.world().retention(&Value::Resource(scope));
    assert!(
        !report
            .get("objects")
            .and_then(Json::as_array)
            .unwrap()
            .iter()
            .any(|j| j.get("id").and_then(Json::as_i64) == Some(object.index as i64))
    );
}

#[test]
fn public_complete_removes_pending_operation() {
    let mut world = World::default();
    let cap = net(&mut world);
    let op = world.submit_fetch(0, cap, Value::Unit);
    world.complete(op, Value::ok(Value::Unit));
    assert!(world.caps[cap.set].pending.is_empty());
    world.respond(cap, Value::ok(Value::int(9)));
    assert_eq!(world.caps[cap.set].responses.len(), 1);
}

#[test]
fn completed_body_result_survives_cancellation() {
    let mut scheduler = Scheduler::new(World::default());
    let target = scheduler
        .spawn_root(Box::new(|cx| {
            cx.yield_now()?;
            Ok(Value::int(7))
        }))
        .unwrap();
    scheduler.step(target).unwrap();
    scheduler.world_mut().cancel(0, target);
    let waiter = scheduler
        .spawn_root(Box::new(move |cx| cx.join(target, false, vec![])))
        .unwrap();
    scheduler.step(waiter).unwrap();
    scheduler.run_until_idle().unwrap();
    assert_eq!(
        scheduler.result(waiter),
        Some(&Ok(Value::ok(Value::int(7))))
    );
    scheduler.world_mut().cancel(0, target);
    let late = scheduler
        .spawn_root(Box::new(move |cx| cx.join(target, false, vec![])))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert_eq!(scheduler.result(late), Some(&Ok(Value::ok(Value::int(7)))));
}

#[test]
fn child_closing_its_scope_never_joins_itself() {
    let mut world = World::default();
    let scope = world.open_resource(0, DefId(0), vec![], true);
    let child = world
        .spawn(
            0,
            Some(scope),
            vec![],
            Box::new(move |cx| {
                cx.close_resource(scope, vec![])?;
                Ok(Value::Unit)
            }),
        )
        .unwrap();
    let mut scheduler = Scheduler::new(world);
    scheduler.run_until_idle().unwrap();
    assert!(scheduler.result(child).is_some());
}

#[test]
fn hole_and_trap_wake_waiters_with_the_original_outcome() {
    for code in ["E_HOLE_REACHED", "E_ASSERT_FAILED"] {
        let mut scheduler = Scheduler::new(World::default());
        let target = scheduler
            .spawn_root(Box::new(move |_| Err(Trap::new(code, "body failed"))))
            .unwrap();
        let waiter = scheduler
            .spawn_root(Box::new(move |cx| cx.join(target, false, vec![])))
            .unwrap();
        scheduler.step(waiter).unwrap();
        scheduler.step(target).unwrap();
        assert!(matches!(
            scheduler.world().schedule.tasks[&waiter].state,
            TaskState::Runnable
        ));
        if code == "E_HOLE_REACHED" {
            scheduler.run_until_idle().unwrap();
            assert_eq!(
                scheduler.result(waiter).unwrap().as_ref().unwrap_err().code,
                code
            );
        }
    }
}
