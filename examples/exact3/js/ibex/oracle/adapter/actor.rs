fn schedule_timer() {
    let labels = &mut self.labels;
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
        labels.push(None);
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
    labels[slot as usize] = Some(label.into());
    Ok(self.slots[slot as usize * 3])
}

fn cancel_timer() {
    let slot = crate::k::ibx_cancel(&mut self.clock, &mut self.slots, id).unwrap();
    if slot == u32::MAX {
        return false;
    }
    self.labels[slot as usize] = None;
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
            let label = &mut self.labels[x[0] as usize];
            ScheduledTimer {
                id: x[1],
                fire_at_ms: x[2] as i64,
                repeat_ms: (x[3] != 0).then_some(x[3] as i64),
                label: if x[3] == 0 {
                    label.take().unwrap()
                } else {
                    label.clone().unwrap()
                },
            }
        })
        .collect()
}

fn begin_shutdown() {
    self.state = ActorState::ShuttingDown;
    let n = crate::k::ibx_shutdown(&mut self.clock, &mut self.slots).unwrap();
    self.labels.clear();
    self.slots.clear();
    self.engine = None;
    self.state = ActorState::Closed;
    n as usize
}
