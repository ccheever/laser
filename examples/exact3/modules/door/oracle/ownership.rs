use exact_engine_api::{DurableCompletion, Recovery};
use exact_module_door::{
    lease::*, Binding, CallOrigin, CallbackAuthority, ModuleDoor, PermissionState, SessionGrants,
};
use exact_module_schema::*;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
include!("fixture.inc");

const PKG: &str = "@exact/demo";
fn open(schema: ModuleSchema) -> Result<ModuleDoor, String> {
    let mut grants = SessionGrants::default();
    grants.allow_capability("demo.use");
    let mut door = ModuleDoor::new(1, 2, Target::Ios, vec![schema], grants, false)?;
    door.bind_package(
        PKG,
        "default",
        Binding::Real,
        BTreeSet::from(["core".into()]),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    Ok(door)
}
fn predicate_probe() {
    // Each delivery has one eligible predicate and a valid typed reply.
    // The Rust reference supplies the expected result for each side.
    for rate in [9, 10] {
        let mut door = open(door_test_schema()).unwrap();
        let mut reg = HostCoordinatorRegistry::default();
        door.register_response_predicates(
            PKG,
            vec![ResponsePredicate {
                name: "limit".into(),
                operation: "outerRetained".into(),
                lhs: PredicateTerm::RequestField {
                    field: "rate".into(),
                },
                op: PredicateOp::Lt,
                rhs: PredicateTerm::IntLit { value: 10 },
                admission: true,
            }],
        );
        let (ctx, _) = door
            .admit_call(
                &mut reg,
                PKG,
                "outerRetained",
                &BTreeMap::from([("rate".into(), json!(rate))]),
                1,
                CallOrigin::App,
                false,
                true,
                false,
                None,
                None,
            )
            .unwrap();
        let accepted = match door.deliver_reply(&mut reg, ctx.request_id, &Ok(json!(true))) {
            Ok(_) => true,
            Err(exact_module_door::DoorError::ProtocolViolation { predicate, .. })
                if predicate == "limit" =>
            {
                false
            }
            other => panic!("unexpected delivery {other:?}"),
        };
        println!("predicate {}", u8::from(accepted));
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--predicate-probe") {
        return predicate_probe();
    }
    handle_observations();
    view_observations();
    stream_observations();
    let mut door = open(door_test_schema()).unwrap();
    let mut reg = HostCoordinatorRegistry::default();
    println!(
        "{:?} {:?}",
        door.binding_of("unknown"),
        door.binding_of(PKG)
    );
    for (i, key) in ["a", "b", "a", "b", "c"].into_iter().enumerate() {
        let i = i as u64;
        door.settle_durable(
            i,
            key,
            DurableCompletion {
                operation: i,
                attempt: i + 7,
                recovery: Recovery::Unknown,
                outcome: Ok(vec![0, i as u8]),
            },
        );
        println!(
            "{:?} {:?} {:?}",
            door.lookup_durable("a"),
            door.lookup_durable("b"),
            door.lookup_durable("missing")
        );
    }
    for (i, origin) in [
        CallOrigin::App,
        CallOrigin::Tool,
        CallOrigin::UserGesture,
        CallOrigin::Internal,
        CallOrigin::SystemWake,
    ]
    .into_iter()
    .enumerate()
    {
        let args = BTreeMap::from([("rate".into(), json!(i + 1))]);
        let result = door.admit_call(
            &mut reg,
            PKG,
            "outerRetained",
            &args,
            i as u64,
            origin,
            false,
            true,
            false,
            None,
            [None, Some(0), Some(1), None, Some(u64::MAX)][i],
        );
        println!("{result:?} {:?}", door.pending_call(i as u64 + 1));
    }
    for id in [2, 0, u64::MAX, 1, 3, 4, 5] {
        let auth = CallbackAuthority {
            request_id: id,
            session_id: 1,
            generation: 2,
            owner: u64::MAX - id,
            lease_id: (id != 0).then_some(LeaseId(id)),
        };
        println!("{:?}", door.deliver_callback(auth, "onStep"));
        println!(
            "{:?} {:?}",
            door.cancel_call(&mut reg, id),
            door.pending_call(3)
        );
    }
    println!("{:?}", door.trace());
    let mut samples = vec![
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
        1.0,
        -1.0,
        f64::MAX,
    ];
    let mut seed = 0x5eed_u64;
    for _ in 0..64 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        samples.push(f64::from_bits(seed));
    }
    for &x in &samples {
        for (min, max) in [(Some(x), None), (None, Some(x))] {
            let mut schema = door_test_schema();
            let op = &mut schema.operations[0];
            op.args[0].ty = TypeRef::Float { min, max };
            let mut d = match open(schema) {
                Ok(d) => d,
                Err(err) => {
                    println!("bound {:x} {err:?}", x.to_bits());
                    continue;
                }
            };
            for v in [x, 0.0, -0.0, 1.0, -1.0] {
                let args = BTreeMap::from([("rate".into(), json!(v))]);
                let result = d.admit_call(
                    &mut reg,
                    PKG,
                    "outerRetained",
                    &args,
                    1,
                    CallOrigin::App,
                    false,
                    true,
                    false,
                    None,
                    None,
                );
                let bits = result
                    .as_ref()
                    .ok()
                    .and_then(|(ctx, _)| d.pending_call(ctx.request_id))
                    .and_then(|p| p.args["rate"].as_f64())
                    .map(f64::to_bits);
                println!(
                    "float {:x} {:x} {result:?} {bits:?}",
                    x.to_bits(),
                    v.to_bits()
                );
                if let Ok((ctx, _)) = result {
                    d.complete_call(&mut reg, ctx.request_id, false).unwrap();
                }
            }
        }
    }
}

fn stream_observations() {
    use exact_module_door::streams::*;
    #[derive(Debug, PartialEq, Eq)]
    struct Item(u32);
    impl Clone for Item {
        fn clone(&self) -> Self {
            println!("clone {}", self.0);
            Item(self.0)
        }
    }
    impl Drop for Item {
        fn drop(&mut self) {
            println!("drop {}", self.0)
        }
    }
    for cap in [0, 1, 2, 3, 7, u32::MAX] {
        let mut q = LossTolerantStream::new(cap);
        let mut l = LosslessStream::new(cap);
        let mut a = LatestValueStream::new(HostClockMode::HeadlessSessionClock, cap);
        let mut b = LatestValueStream::new(HostClockMode::GraphicalFrame, cap);
        for i in 0..10 {
            let old = q.clone();
            q.push(Item(i));
            a.push(u64::MAX - i as u64, i);
            b.push(5, i);
            println!(
                "eq {} {} {} {} {}",
                q == old,
                q == q.clone(),
                a == b,
                a == a.clone(),
                a == LatestValueStream::new(HostClockMode::HeadlessSessionClock, cap)
            );
            let old = l.clone();
            println!(
                "lossless {:?} {} {}",
                l.push(Item(i)),
                l == old,
                l == l.clone()
            );
            if i % 3 == 2 {
                let mut count = 0;
                let result = l.drain_batch(1, |batch| {
                    count += batch.len();
                    Ok(())
                });
                println!("callback {count} {result:?}");
            }
        }
        for cause in ["a", "b"] {
            let mut r = q.clone();
            let mut t = q.clone();
            let _ = r.drain_batch(2, |_| Err(StreamRefusal::CommitRefused(cause.into())));
            let _ = t.drain_batch(2, |_| Ok(()));
            t.end();
            println!("terminal {} {}", r == q, r == t);
            let mut x = LosslessStream::new(cap);
            x.push(1).unwrap();
            let mut y = x.clone();
            let _ = x.drain_batch(2, |_| Err(StreamRefusal::CommitRefused(cause.into())));
            let _ = y.drain_batch(2, |_| Err(StreamRefusal::CommitRefused("b".into())));
            println!("refused {} {:?}", x == y, x.push(4));
        }
    }
}

fn view_observations() {
    use exact_module_door::views::*;
    struct Name;
    impl From<Name> for String {
        fn from(_: Name) -> String {
            println!("converted name");
            String::from("name")
        }
    }
    let mut gate = ViewCommandGate::default();
    let t = ViewIncarnation {
        session_id: 1,
        generation: 2,
        view_id: 0,
        incarnation: u64::MAX,
    };
    let mut door = open(door_test_schema()).unwrap();
    let mut state = door.availability(PKG, "core", &BTreeMap::new());
    println!("callable {}", state.is_callable());
    state.permission = PermissionState::Denied;
    println!("denied {}", state.is_callable());
    door.publish_value(PKG, "published", json!([1, 2]));
    door.snapshots.freeze_turn();
    println!("map {:?}", door.snapshots.snapshot_map());
    for rev in [1, 2] {
        println!(
            "record {:?}",
            door.record_view_command(true, t, rev, "ready", json!(rev), ViewReplayPolicy::Once)
        );
    }
    println!("mount {:?}", door.acknowledge_view_mount(t, 1));
    println!("retired {:?}", door.retire_view(t));
    println!("trace {:?}", door.trace());
    for phase in 0..3 {
        for accepted in [false, true] {
            let item =
                gate.record_on_commit(accepted, t, 0, Name, json!(phase), ViewReplayPolicy::Once);
            println!("command {accepted} {item:?} {:?}", gate.discarded());
        }
        if phase == 0 {
            println!("reload {:?}", gate.on_plan_reload());
        } else {
            println!("retire {:?}", gate.retire_incarnation(t));
        }
        println!("discarded {:?}", gate.discarded());
    }
    let mut map = PublishedSnapshots::default();
    for n in 0..12 {
        let old = map.clone();
        let k = format!("{}", n % 4);
        map.publish("pkg", &k, json!({"name":n,"data":[null,0]}));
        println!(
            "published {} {} {:?} {:?}",
            old == map,
            map == map.clone(),
            map.read("pkg", &k),
            map.snapshot_map()
        );
        if n % 3 == 2 {
            let staged = map.clone();
            map.freeze_turn();
            println!(
                "frozen {} {} {:?} {:?}",
                staged == map,
                map == map.clone(),
                map.read("pkg", &k),
                map.snapshot_map()
            );
        }
    }
}

fn handle_observations() {
    use exact_module_door::handles::*;
    struct Stop;
    impl From<Stop> for String {
        fn from(_: Stop) -> String {
            panic!("conversion stopped")
        }
    }
    let mut h = HandleTable::default();
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        h.allocate("kind", Stop, "provider", Binding::Real, 1, 2)
    }));
    println!("conversion {} {}", stopped.is_err(), h.active_count());
    let mut ids = vec![];
    for s in 0..24 {
        let id = h.allocate("kind", "pkg", "provider", Binding::Real, s % 3, 2);
        ids.push(id);
        println!(
            "handle {:?} {:?}",
            id,
            h.validate_for_consumer(id, "kind", s % 3, 2, Binding::Real, false)
        );
        println!(
            "retain {:?} {:?}",
            h.retain(id, s % 3, 2),
            h.validate_for_consumer(id, "kind", s % 3, 2, Binding::Real, false)
        );
        println!(
            "release {} {:?}",
            h.release(id),
            h.validate_for_consumer(id, "kind", s % 3, 2, Binding::Real, false)
        );
    }
    for &id in ids.iter().rev().step_by(4) {
        println!(
            "release {:?} {} {:?}",
            id,
            h.release(id),
            h.released_order()
        );
    }
    for session in [1, 0, 1, 2, 3] {
        let old = h.clone();
        println!(
            "destroy {session} {:?} {:?} {:?} {}",
            h.destroy_session(session),
            h.released_order(),
            old.released_order(),
            h.active_count()
        );
    }
}
