        // Encode the two streams under the same exclusive World loan.
        fn stream<T: Data>(rows: &[T]) -> (Vec<u8>, Vec<u32>) {
            let mut writer = Writer::new();
            let mut offsets = Vec::with_capacity(rows.len());
            for row in rows {
                offsets.push(u32::try_from(writer.as_bytes().len()).expect("outbox offset"));
                row.encode(&mut writer);
            }
            (writer.into_bytes(), offsets)
        }
        let box_ = self.world.outbox.get_mut();
        let (mut m, mut mr) = stream(&box_.messages);
        let (mut c, mut cr) = stream(&box_.cues);
        let mode = match policy { Policy::Live => 0, Policy::Staged => 1, Policy::Replay => 2 };
        let mut order = vec![0; mr.len() + cr.len()];
        let plan = k::gc_history_mail_plan(self.lifetime.0, box_.digest, confirmed, delivery.through,
            mode, seeded, &mut m, &mut c, &mut mr, &mut cr,
            &mut order).unwrap();
        assert_eq!(plan.full, 0);
        let messages = box_.messages.drain(..plan.messages as usize);
        let mut messages: Vec<_> = messages.map(Some).collect();
        let cues = box_.cues.drain(..plan.cues as usize);
        let mut cues: Vec<_> = cues.map(Some).collect();
        // Invalidate the private per-tick cue cache, keeping the
        // original digest and both remaining stream allocations.
        if plan.cues != 0 {
            let old = std::mem::take(box_);
            box_.messages = old.messages;
            box_.cues = old.cues;
            box_.digest = old.digest;
        }
        delivery.through = plan.through;
        if sealed { return Ok(Vec::new()); }
        Ok(order[..plan.written as usize].iter().map(|&item| {
            let i = item as u32 as usize;
            match item >> 32 {
                0 => Outbound::Message(messages[i].take().unwrap()),
                1 => Outbound::Cue(cues[i].take().unwrap()),
                2 => Outbound::Replayed(cues[i].take().unwrap()),
                _ => unreachable!(),
            }
        }).collect())
