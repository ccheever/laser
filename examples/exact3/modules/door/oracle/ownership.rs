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
fn main() {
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
