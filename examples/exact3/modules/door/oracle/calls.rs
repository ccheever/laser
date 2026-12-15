use exact_module_door::{ModuleDoor, PermissionState, SessionGrants};
use exact_module_schema::*;
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;
include!("fixture.inc");

fn fixture() -> (ModuleDoor, HostCoordinatorRegistry) {
    let mut schema = door_test_schema();
    let mut op = schema.operations[1].clone();
    op.name = "takeBytes".into();
    op.resources.clear();
    op.args = vec![FieldDecl {
        name: "png".into(),
        ty: TypeRef::Bytes {
            max_bytes: Some(16),
        },
        optional: false,
        doc: "".into(),
    }];
    op.result = TypeRef::Bytes {
        max_bytes: Some(16),
    };
    schema.operations.push(op);
    let mut grants = SessionGrants::default();
    grants.allow_capability("demo.use");
    let mut door = ModuleDoor::new(1, 1, Target::Ios, vec![schema], grants, true).unwrap();
    door.bind_package(
        "@exact/demo",
        "default",
        Binding::Real,
        BTreeSet::from(["core".into()]),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    (door, HostCoordinatorRegistry::default())
}

fn invalid(error: DoorError) -> u64 {
    match error {
        DoorError::InvalidArgument { reason, .. } if reason.starts_with("a byte buffer") => 101,
        DoorError::InvalidArgument { reason, .. } if reason == "passed more than once" => 102,
        DoorError::InvalidArgument { reason, .. } if reason == "expected byte array" => 113,
        DoorError::InvalidArgument { reason, .. } if reason.starts_with("byte length") => 103,
        DoorError::InvalidArgument { reason, .. } if reason == "missing required argument" => 121,
        e => panic!("{e:?}"),
    }
}

fn base(result_ty: u64, operation: u64, flags: u64) {
    step(80, &[1, 1, 0, 1], 1);
    step(81, &[1], 2);
    step(83, &[1, 2, 3, 0, 1], 3);
    step(84, &[1, 3], 4);
    step(85, &[1, 2, 2, 1, 1], 0);
    step(89, &[1, 3], 6);
    step(87, &[4], 7);
    step(88, &[6, 4], 8);
    step(82, &[1, operation, 3, flags, 0, result_ty], 9);
}
fn buffers() {
    for (i, (json, lengths)) in [
        (None, vec![16]),
        (None, vec![17]),
        (Some(json!([1])), vec![1]),
        (None, vec![1, 1]),
        (None, vec![1]),
        (None, vec![]),
        (Some(json!({"$byteLength":8})), vec![]),
        (Some(json!([1, 2])), vec![]),
        (None, vec![0]),
    ]
    .into_iter()
    .enumerate()
    {
        start(&format!("buffer{i}"));
        let (mut door, mut reg) = fixture();
        base(10, 5, 0);
        step(71, &[5, 16], 10);
        step(72, &[9, 6, 10], 11);
        step(73, &[0, 0, 7], 12);
        let mut at = 13;
        let mut args = BTreeMap::new();
        if let Some(value) = json {
            step(
                73,
                &[
                    12,
                    6,
                    if value.is_array() { 6 } else { 7 },
                    0,
                    value.as_array().map_or(1, |a| a.len() as u64),
                ],
                at,
            );
            args.insert("png".into(), value);
            at += 1;
        }
        let bytes = [7; 17];
        let parts = lengths
            .iter()
            .map(|&len| (if i == 4 { "jpeg" } else { "png" }, &bytes[..len]))
            .collect::<Vec<_>>();
        for (name, buf) in &parts {
            step(
                74,
                &[12, if *name == "png" { 6 } else { 7 }, buf.len() as u64],
                at,
            );
            at += 1;
        }
        let result = door.admit_call_with_bytes(
            &mut reg,
            "@exact/demo",
            "takeBytes",
            &args,
            &parts,
            1,
            CallOrigin::App,
            false,
            true,
        );
        let status = result.as_ref().map_or_else(|e| invalid(e.clone()), |_| 1);
        step(91, &[1, 5, 12, 1, 0, 0, 1], status);
        field(1, 5, 1);
        step(1, &[92], door.pending_call_count() as u64);
        if i == 1 {
            field(0, 2, 17);
            field(0, 3, 16);
        }
        if let Ok((ctx, _)) = result {
            let reply = if i == 7 {
                json!({"$byteLength":8})
            } else {
                json!([1, 2, 3])
            };
            // Each successful admission allocates proposal, clock, context, pending and event.
            at += 5;
            step(
                73,
                &[
                    0,
                    0,
                    if i == 7 { 7 } else { 6 },
                    0,
                    if i == 7 { 1 } else { 3 },
                ],
                at,
            );
            let result = door.deliver_reply(&mut reg, ctx.request_id, &Ok(reply));
            step(
                113,
                &[ctx.request_id, 1, at, 8],
                result.map_or_else(invalid, |_| 0),
            );
            step(1, &[92], door.pending_call_count() as u64);
            if i == 7 {
                step(73, &[0, 0, 6, 0, 1], at + 1);
                let result = door.deliver_reply(&mut reg, ctx.request_id, &Ok(json!([9])));
                step(
                    113,
                    &[ctx.request_id, 1, at + 1, 8],
                    result.map_or_else(invalid, |_| 0),
                );
            }
            step(
                113,
                &[ctx.request_id],
                match door.complete_call(&mut reg, ctx.request_id, false) {
                    Err(DoorError::DuplicateResolution { .. }) => 1,
                    _ => 0,
                },
            );
        }
    }
}

fn calls() {
    for mode in 0..5 {
        start(&format!("calls{mode}"));
        let (mut door, mut reg) = fixture();
        base(10, 5, 8);
        step(71, &[1], 10);
        step(71, &[2, 1, 100, 3], 11);
        step(72, &[9, 6, 11], 12);
        step(73, &[0, 0, 7], 13);
        step(73, &[13, 6, 3, 10, 0, 10f64.to_bits()], 14);
        step(94, &[9, 11], 15);
        step(94, &[9, 12], 16);
        step(94, &[9, 13], 17);
        let args = BTreeMap::from([("rate".into(), json!(10))]);
        let admit = |door: &mut ModuleDoor, reg: &mut HostCoordinatorRegistry| {
            let (ctx, adm) = door
                .admit_call(
                    reg,
                    "@exact/demo",
                    "outerRetained",
                    &args,
                    1,
                    CallOrigin::App,
                    false,
                    true,
                    false,
                    None,
                    None,
                )
                .unwrap();
            let (tag, id) = match adm {
                Admission::Acquired(l) => (1, l.0),
                Admission::Queued(w) => (3, w.0),
                _ => unreachable!(),
            };
            step(91, &[1, 5, 13, 1, 0, 0, 1], tag);
            field(0, 0, id);
            field(1, 5, ctx.request_id);
            step(1, &[92], door.pending_call_count() as u64);
        };
        admit(&mut door, &mut reg);
        let auth = door.issue_callback_authority(1).unwrap();
        step(109, &[1], 1);
        field(0, 6, auth.lease_id.unwrap().0);
        if mode == 0 {
            step(106, &[1], door.retire_stale_call(&mut reg, 1) as u64);
            door.advance_generation();
            step(107, &[], door.generation);
            step(
                110,
                &[1, 1, 1, 1],
                door.deliver_callback(auth, "onStep").is_ok() as u64,
            );
        }
        admit(&mut door, &mut reg);
        step(
            113,
            &[2],
            match door.complete_call(&mut reg, 2, false) {
                Err(DoorError::LeasePending { .. }) => 3,
                _ => 0,
            },
        );
        if mode == 0 {
            for id in [1, 1, 2] {
                step(106, &[id], door.retire_stale_call(&mut reg, id) as u64);
            }
            let auth = door.issue_callback_authority(2).unwrap();
            step(109, &[2], 1);
            field(0, 6, auth.lease_id.unwrap().0);
            door.complete_call(&mut reg, 2, false).unwrap();
            step(113, &[2], 0);
        } else if mode == 1 {
            door.advance_generation();
            step(107, &[], door.generation);
            step(106, &[2], door.retire_stale_call(&mut reg, 2) as u64);
            door.complete_call(&mut reg, 1, false).unwrap();
            step(113, &[1], 0);
        } else {
            if mode == 3 {
                admit(&mut door, &mut reg);
            }
            let w = door.complete_call(&mut reg, 1, false).unwrap();
            step(113, &[1], 0);
            step(1, &[59], w.len() as u64);
            step(5, &[59, 0, 1], w[0].0);
            let w = door.cancel_call(&mut reg, 2);
            step(105, &[2], w.len() as u64);
            step(
                113,
                &[2],
                match door.complete_call(&mut reg, 2, false) {
                    Err(DoorError::Cancelled { .. }) => 2,
                    _ => 0,
                },
            );
            if mode == 3 {
                step(109, &[3], 1);
                field(
                    0,
                    6,
                    door.issue_callback_authority(3)
                        .unwrap()
                        .lease_id
                        .unwrap()
                        .0,
                );
                door.complete_call(&mut reg, 3, false).unwrap();
                step(113, &[3], 0);
            }
        }
        admit(&mut door, &mut reg);
        step(1, &[96], door.trace().len() as u64);
    }
}
