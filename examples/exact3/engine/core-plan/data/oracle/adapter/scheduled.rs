use super::*;
use super::data::Delivered;
use crate::cpdata::ffi;
use exact_core_data::{Capability, Due};

fn request(due: Due) -> (u32, usize) {
    match due {
        Due::Then(i) => (0, i),
        Due::Queue(i) => (1, i),
        Due::Timer(i) => (2, i),
        Due::Poll(i) => (3, i),
        Due::LiveTime => (4, 0),
    }
}

pub(super) fn step<const DATA: bool, const SELECT: u32>(
    session: &mut Session<DATA, SELECT>, at: f64, due: Due,
) -> Result<Vec<SlotsId>, ActionError> {
    let (tag, index) = request(due);
    match ffi::cp_data_step(tag).unwrap() {
        0 => Ok(Vec::new()),
        1 => {
            let id = session.plan.mutations[index].then.unwrap();
            let follow = |s: &mut Session<DATA, SELECT>, armed, time| {
                s.state.as_mut().unwrap().data.as_mut().unwrap().set_follow(index, armed, time)
            };
            follow(session, false, session.now_ms);
            let result = session.invoke(id, &[], Context::default(), |_, _| Ok(()));
            let error = match &result {
                Ok(_) => 0,
                Err(ActionError::Core(CoreVerdict::ResourceExhausted)) => 1,
                Err(ActionError::Core(CoreVerdict::Door(_))) => 2,
                Err(_) => 3,
            };
            if ffi::cp_data_rearm(tag, error).unwrap() {
                follow(session, true, at);
            }
            result
        }
        2 => session.settle(&Context::default(),
            |_, _| Ok(ActionIntents { head: Some(index), ..Default::default() }),
            |_, _| Ok(())),
        3 => timers::step(session, index, false, at),
        4 => session.tick_live_times(),
        _ => unreachable!(),
    }
}

pub(super) fn deliver<const SELECT: u32>(
    session: &mut Session<true, SELECT>, cap: Capability,
    value: exact_core_data::Answer, now: Option<f64>,
) -> Result<Delivered, ActionError> {
    let mut ids = Vec::new();
    let mut values = Vec::new();
    let mut lend = |s: &Session<true, SELECT>, slot: SlotsId| {
        if ffi::cp_data_preimage(&ids, slot.0).unwrap() as usize == ids.len() {
            ids.push(slot.0);
            values.push(s.slot(slot).cloned());
        }
    };
    if let Some(crate::WorkTarget::Mutation { index, .. }) = session.work_target(cap) {
        let row = &session.plan.mutations[index];
        if ffi::cp_data_capture(true, row.then.is_some(), session.due().is_some()).unwrap() {
            lend(session, row.slot);
        }
    }
    let mut receipt = session.sampled(now, ActionError::MissingRouter, |s| {
        s.settle_reply(cap, value, |_, _| Ok(()))
    })?;
    let mut writes: Vec<_> = receipt.writes.iter().map(|s| s.0).collect();
    session.visit_due(session.now(), |session, _, due| {
        let (tag, index) = request(due);
        match ffi::cp_data_deliver(tag).unwrap() {
            0 => return false,
            1 => {
                let id = session.plan.mutations[index].then.unwrap();
                for i in session.plan.action(id).writes.iter() {
                    lend(session, session.plan.write(i).slot);
                }
            }
            2 => (),
            _ => unreachable!(),
        }
        match session.run_due() {
            Ok(more) => {
                let n = u32::try_from(more.len()).unwrap();
                writes.extend(more.iter().map(|s| s.0));
                let used = ffi::cp_data_writes(&mut writes, n).unwrap();
                writes.truncate(used as usize);
                true
            }
            Err(error) => {
                match ffi::cp_data_refuse(tag, receipt.refused.is_some()).unwrap() {
                    0 => (),
                    1 => receipt.refused = Some((session.plan.mutations[index].then, error)),
                    2 => receipt.refused = Some((None, error)),
                    _ => unreachable!(),
                }
                false
            }
        }
    });
    let same: Vec<_> = writes.iter().map(|&id| {
        let row = ffi::cp_data_preimage(&ids, id).unwrap() as usize;
        u8::from(values.get(row).is_some_and(|v| v.as_ref() == session.slot(SlotsId(id))))
    }).collect();
    let n = ffi::cp_data_retain(&mut writes, &same).unwrap();
    receipt.writes = writes.into_iter().take(n as usize).map(SlotsId).collect();
    Ok(receipt)
}
