pub fn collect() {
    use CapabilityClass::*;
    let mut bytes = Vec::new();
    let mut d = CompletionDoor::new(73);
    let base = d.issue(d.durable_scope(120), Subscription).unwrap();
    for state in 0..4 {
        d.writer = state & 1 != 0;
        d.set_lifecycle(if state & 2 != 0 {
            SessionLifecycle::Suspended
        } else {
            SessionLifecycle::Active
        });
        for change in 0..10 {
            let mut c = base;
            match change {
                1 => c.session_id = 12,
                2 => c.ticket_slot = 999,
                3 => c.ticket_gen = 1,
                4 => c.owner_kind = OwnerKind::Ui,
                5 => c.scope_id = d.ui_scope(),
                6 => c.scope_id = d.durable_scope(121),
                7 => c.class = Timer,
                8 => c.expected_seq = None,
                9 => c.expected_seq = Some(1),
                _ => (),
            }
            for class in [Subscription, Resource] {
                for seq in [None, Some(0), Some(1)] {
                    let verdict = d.validate(c, Completion { class, seq });
                    bytes.extend([
                        verdict.err().map_or(0, |v| v as u8 + 1),
                        d.admission_record_reads() as u8,
                    ]);
                }
            }
        }
    }
    std::fs::write("admission.bin", bytes).unwrap();
    let mut bytes = Vec::new();
    let mut d = CompletionDoor::new(71);
    let mut entries: Vec<(CapabilityRecord, CompletionStatus)> = Vec::new();
    let mut rng = 371u32;
    for i in 0..512 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let op = if i < 8 { i % 3 } else { (rng >> 24) % 10 };
        let key = (rng >> 12) % 11;
        let scope = if key == 0 || op == 0 {
            d.ui_scope()
        } else {
            d.durable_scope(key as u64)
        };
        let index = (rng as usize % entries.len().max(1)) as usize;
        let result = match op {
            0..=2 => match d.issue(scope, [Timer, Resource, Subscription][op as usize]) {
                Ok(c) => {
                    entries.push((c, d.status_cell(c).unwrap()));
                    0
                }
                Err(CoreFault::StaleScope) => 20,
                _ => panic!(),
            },
            3 if i % 7 == 0 => {
                d.retire_scope(scope).unwrap();
                0
            }
            4 => d.cancel(entries[index].0).err().map_or(0, |v| v as u32 + 1),
            _ => {
                let mut cap = entries[index].0;
                if let Some(seq) = &mut cap.expected_seq {
                    *seq = (rng & 3) as u64;
                }
                let cause = (op == 6).then_some(RefusalCause::Fault(CoreFault::DivByZero));
                d.finish(cap, cause).err().map_or(0, |v| v as u32 + 1)
            }
        };
        let (c, hold) = &entries[index];
        let last = entries.last().unwrap().0;
        let seq = d
            .current(*c)
            .map_or(255, |v| v.expected_seq.map_or(254, |v| v as u32));
        for x in [
            op,
            key,
            index as u32,
            rng & 3,
            result,
            d.next,
            d.free.unwrap_or(65536),
            d.live_timers(),
            d.ui_generation as u32,
            last.ticket_slot,
            last.ticket_gen,
            seq,
            hold.refusal().is_some() as u32,
            d.retired_ops.len() as u32,
        ] {
            bytes.extend(x.to_le_bytes());
        }
    }
    std::fs::write("traffic.bin", bytes).unwrap();
}
