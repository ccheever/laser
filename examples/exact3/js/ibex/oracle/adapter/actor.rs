fn schedule_timer() {
    let mut slot = crate::k::ibx_schedule(
        &mut self.clock,
        &mut self.slots,
        delay_ms,
        repeat_ms.unwrap_or(0),
        repeat_ms.is_some(),
    )
    .unwrap();
    if slot == u32::MAX {
        self.slots.resize(self.slots.len() + 3, 0);
        self.labels.push(Default::default());
        slot = crate::k::ibx_schedule(
            &mut self.clock,
            &mut self.slots,
            delay_ms,
            repeat_ms.unwrap_or(0),
            repeat_ms.is_some(),
        )
        .unwrap();
    }
    if slot == u32::MAX - 1 {
        return Err(RuntimeFault::EngineRetired {
            prior_fault: "actor is shutting down".into(),
        });
    }
    if slot == u32::MAX - 2 {
        return Err(RuntimeFault::ForbiddenGlobal {
            name: "setTimeout".into(),
        });
    }
    self.set_label(slot, &label.into());
    Ok(self.slots[slot as usize * 3])
}

fn cancel_timer() {
    let slot = crate::k::ibx_cancel(&mut self.clock, &mut self.slots, id).unwrap();
    if slot == u32::MAX {
        return false;
    }
    self.set_label(slot, "");
    true
}

fn advance_clock_ms() {
    let mut due = vec![0; self.clock[2] as usize * 4];
    let n = crate::k::ibx_advance(&mut self.clock, &mut self.slots, delta_ms, &mut due).unwrap();
    if let Some(engine) = &mut self.engine {
        engine.set_fixed_now_ms(Some(self.clock[0] as i64));
    }
    due[..n as usize * 4]
        .chunks_exact(4)
        .map(|x| {
            let row = crate::k::ibx_delivery(x).unwrap();
            let desc = self.labels[row.slot as usize];
            let a = desc.at as usize;
            let label =
                String::from_utf8(self.label_bytes[a..a + desc.size as usize].to_vec()).unwrap();
            if row.keep == 0 {
                self.set_label(u32::try_from(row.slot).unwrap(), "");
            }
            ScheduledTimer {
                id: row.id,
                fire_at_ms: row.deadline,
                repeat_ms: (row.keep != 0).then_some(row.period),
                label,
            }
        })
        .collect()
}

fn begin_shutdown() {
    let n = crate::k::ibx_shutdown(&mut self.clock, &mut self.slots).unwrap();
    self.labels.clear();
    self.label_bytes.clear();
    self.slots.clear();
    self.engine = None;
    assert!(crate::k::ibx_actor_closed(&mut self.clock).unwrap());
    n as usize
}
fn new() {
    let mut engine = IbexEngine::new(config)?;
    let mut clock = [0; 6];
    let tag = match mode {
        ExecutionMode::StatefulActor => 0,
        ExecutionMode::DrivenVerify => 1,
        ExecutionMode::StatelessCall => 2,
        ExecutionMode::BuildBake => 3,
    };
    match crate::k::ibx_open_actor(&mut clock, tag, account_partition_epoch).unwrap() {
        1 => engine.set_fixed_now_ms(Some(0)),
        0 => (),
        _ => unreachable!(),
    }
    let mut keys = Vec::new();
    for raw in allowed_origins {
        let key = ibx_key(&raw);
        let invalid = || RuntimeFault::BadArguments {
            detail: format!("invalid allowed origin: {raw}"),
        };
        let used = u32::try_from(keys.len()).map_err(|_| invalid())?;
        let size = u32::try_from(key.len())
            .ok()
            .and_then(|n| used.checked_add(n))
            .and_then(|n| n.checked_add(4))
            .ok_or_else(invalid)?;
        keys.resize(size as usize, 0);
        let end = crate::k::ibx_insert_origin(&mut keys, used, &key).unwrap();
        if end == 0 {
            return Err(invalid());
        }
        keys.truncate(end as usize);
    }
    Ok(Self {
        engine: Some(engine),
        keys,
        clock,
        slots: Vec::new(),
        labels: Vec::new(),
        label_bytes: Vec::new(),
    })
}
fn account_partition_epoch() {
    crate::k::ibx_actor_meta(&self.clock, 5).unwrap()
}
fn mode() {
    match crate::k::ibx_actor_meta(&self.clock, 3).unwrap() {
        0 => ExecutionMode::StatefulActor,
        1 => ExecutionMode::DrivenVerify,
        2 => ExecutionMode::StatelessCall,
        3 => ExecutionMode::BuildBake,
        _ => unreachable!(),
    }
}
fn state() {
    match crate::k::ibx_actor_meta(&self.clock, 4).unwrap() {
        0 => ActorState::Running,
        1 => ActorState::ShuttingDown,
        2 => ActorState::Closed,
        _ => unreachable!(),
    }
}
fn check_origin_grant() {
    let key = ibx_key(url);
    match crate::k::ibx_grant(self.clock[3], &self.keys, &key).unwrap() {
        0 => Ok(()),
        1 => Err(RuntimeFault::ForbiddenGlobal {
            name: format!("fetch({})", String::from_utf8(key).unwrap()),
        }),
        2 => Err(RuntimeFault::ForbiddenGlobal {
            name: "fetch".into(),
        }),
        _ => Err(RuntimeFault::BadArguments {
            detail: format!("invalid URL origin: {url}"),
        }),
    }
}
