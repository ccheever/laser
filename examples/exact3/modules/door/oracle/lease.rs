use exact_module_door::lease::*;
use exact_module_schema::{ContentionPolicy, CoordinatorPolicy, ResourceKey};
use std::collections::BTreeSet;

fn leases() {
    start("coordinator");
    let mut reg = HostCoordinatorRegistry::default();
    let a = ResourceKey::new("coordinator:@exact/demo", "audio-session");
    step(51, &[1], reg.policy(&a).map_or(0, |p| p as u64 + 1));
    for policy in [
        CoordinatorPolicy::Share,
        CoordinatorPolicy::ExclusiveLease,
        CoordinatorPolicy::RefuseSecond,
    ] {
        reg.register(a.clone(), policy);
        step(50, &[1, policy as u64 + 1], 0);
        step(51, &[1], reg.policy(&a).unwrap() as u64 + 1);
        for sid in [1, 1, 2] {
            let can = reg.can_acquire(&a, sid);
            step(52, &[1, sid], can.map_or(2, |x| x as u64));
            if sid == 1 {
                reg.mark_acquired(&a, sid);
                step(53, &[1, sid], 0);
            }
            step(56, &[1], reg.active_holders(&a) as u64);
        }
        reg.mark_released(&a, 1);
        step(54, &[1, 1], 0);
    }
    for id in [1, 2] {
        reg.mark_acquired(&a, id);
        step(53, &[1, id], 0);
    }
    for id in [1, 1, 2] {
        reg.destroy_session(id);
        step(55, &[id], 0);
        step(56, &[1], reg.active_holders(&a) as u64);
    }
    start("leases");
    let mut mgr = LeaseManager::default();
    let a = ResourceKey::new("@exact/demo", "a");
    let b = ResourceKey::new("@exact/demo", "b");
    let c = ResourceKey::new("@exact/demo", "c");
    let mut reg = HostCoordinatorRegistry::default();
    reg.register(a.clone(), CoordinatorPolicy::ExclusiveLease);
    step(50, &[1, 2], 0);
    let admit = |mgr: &mut LeaseManager,
                 reg: &mut HostCoordinatorRegistry,
                 req: u64,
                 name: u64,
                 keys: &[u64],
                 retain: bool,
                 busy: bool,
                 parent: u64| {
        let resources = keys
            .iter()
            .map(|k| [&a, &b, &c][*k as usize - 1].clone())
            .collect();
        let op = [
            "outerRetained",
            "innerAllowed",
            "undeclaredInner",
            "expandingOp",
        ][name as usize - 1];
        let allowed = if retain {
            BTreeSet::from(["innerAllowed".into(), "expandingOp".into()])
        } else {
            BTreeSet::new()
        };
        let result = mgr.admit(
            reg,
            1,
            req,
            op,
            &resources,
            if busy {
                ContentionPolicy::Busy
            } else {
                ContentionPolicy::Queue
            },
            retain,
            allowed,
            (parent != 0).then_some(LeaseId(parent)),
        );
        step(
            60,
            &[0, 1, req, name, retain as u64, 0, busy as u64, parent],
            0,
        );
        for k in keys {
            step(61, &[*k], 0);
        }
        if retain {
            step(62, &[2], 0);
            step(62, &[4], 0);
        }
        let (tag, id) = match result {
            Ok(Admission::Acquired(l)) => (1, l.0),
            Ok(Admission::Inherited(l)) => (2, l.0),
            Ok(Admission::Queued(w)) => (3, w.0),
            Err(DoorError::Cancelled { .. }) => (4, 0),
            Err(DoorError::StaleLease { .. }) => (5, 0),
            Err(DoorError::ReentrancyError { reason }) if reason.contains("outside") => (7, 0),
            Err(DoorError::ReentrancyError { .. }) => (6, 0),
            Err(DoorError::Busy { .. }) => (8, 1),
            other => panic!("{other:?}"),
        };
        step(63, &[], tag);
        if id != 0 {
            field(0, 0, id);
        }
        step(1, &[55], mgr.queued_len() as u64);
        step(56, &[1], reg.active_holders(&a) as u64);
    };
    let release =
        |mgr: &mut LeaseManager, reg: &mut HostCoordinatorRegistry, id: u64, mutated: bool| {
            let w = mgr.release(reg, LeaseId(id), mutated);
            step(64, &[id, mutated as u64], w.len() as u64);
            for (i, (wait, req, l)) in w.into_iter().enumerate() {
                for (j, v) in [wait.0, req, l.0].into_iter().enumerate() {
                    step(5, &[59, i as u64, j as u64], v);
                }
            }
            step(69, &[id], mgr.is_active(LeaseId(id)) as u64);
        };
    admit(&mut mgr, &mut reg, 100, 2, &[3], false, false, 0);
    release(&mut mgr, &mut reg, 1, false);
    start("nested");
    let mut mgr = LeaseManager::default();
    step(50, &[1, 2], 0);
    admit(&mut mgr, &mut reg, 1, 1, &[1, 2], true, false, 0);
    admit(&mut mgr, &mut reg, 90, 4, &[3], false, true, 1);
    step(1, &[61], 1);
    admit(&mut mgr, &mut reg, 91, 2, &[1], false, false, 1);
    release(&mut mgr, &mut reg, 1, false);
    step(1, &[62], 0);
    admit(&mut mgr, &mut reg, 2, 2, &[1], false, false, 1);
    release(&mut mgr, &mut reg, 1, true);
    admit(&mut mgr, &mut reg, 3, 3, &[1], false, false, 1);
    admit(&mut mgr, &mut reg, 4, 4, &[3], false, true, 1);
    admit(&mut mgr, &mut reg, 5, 2, &[1], false, false, 0);
    step(70, &[5], u64::from(mgr.is_cancelled(5)));
    step(66, &[5], mgr.cancel_without_lease(5) as u64);
    step(70, &[5], u64::from(mgr.is_cancelled(5)));
    step(70, &[6], u64::from(mgr.is_cancelled(6)));
    // A cancelled request wins even when its parent is stale.
    admit(&mut mgr, &mut reg, 5, 3, &[3], false, true, 999);
    admit(&mut mgr, &mut reg, 5, 2, &[1], false, false, 0);
    admit(&mut mgr, &mut reg, 6, 2, &[1], false, true, 0);
    for (req, key) in [(7, 1), (8, 1), (9, 2)] {
        admit(&mut mgr, &mut reg, req, 2, &[key], false, false, 0);
    }
    release(&mut mgr, &mut reg, 1, false);
    release(&mut mgr, &mut reg, 2, true);
    release(&mut mgr, &mut reg, 2, true);
    admit(&mut mgr, &mut reg, 10, 2, &[1], false, false, 1);
    mgr.destroy_session(&mut reg, 1);
    step(67, &[1], 0);
    step(56, &[1], reg.active_holders(&a) as u64);
    step(69, &[4], mgr.is_active(LeaseId(4)) as u64);
    start("epochs");
    let mut mgr = LeaseManager::default();
    let mut reg = HostCoordinatorRegistry::default();
    reg.register(a.clone(), CoordinatorPolicy::ExclusiveLease);
    step(50, &[1, 2], 0);
    admit(&mut mgr, &mut reg, 1, 1, &[1], false, false, 0);
    let (token, _) = mgr.suspend_non_reentrant(&mut reg, LeaseId(1)).unwrap();
    step(65, &[1], 1);
    field(0, 2, token.request_id);
    step(56, &[1], reg.active_holders(&a) as u64);
    step(1, &[62], token.epochs.len() as u64);
    step(5, &[62, 0, 0], 1);
    step(5, &[62, 0, 1], token.epochs[&a]);
    step(68, &[1, 0], 1);
    admit(&mut mgr, &mut reg, 2, 2, &[1], false, false, 0);
    release(&mut mgr, &mut reg, 2, true);
    let res = mgr.resume_non_reentrant(&mut reg, 1, "op1", &token, ContentionPolicy::Queue);
    step(68, &[1, token.epochs[&a]], res.is_ok() as u64);
    for epoch in [0, 1] {
        let mut token = token.clone();
        token.epochs.insert(a.clone(), epoch);
        let result = mgr.resume_non_reentrant(&mut reg, 1, "op1", &token, ContentionPolicy::Queue);
        step(123, &[1, token.request_id, 1, 0], 0);
        step(61, &[1], 0);
        step(124, &[1, epoch], 0);
        step(
            125,
            &[],
            match result {
                Err(DoorError::StaleLease { lease_id: 0 }) => 5,
                Ok(Admission::Acquired(_)) => 1,
                other => panic!("{other:?}"),
            },
        );
        step(56, &[1], reg.active_holders(&a) as u64);
    }
    step(
        65,
        &[1],
        mgr.suspend_non_reentrant(&mut reg, LeaseId(1)).is_ok() as u64,
    );
}
