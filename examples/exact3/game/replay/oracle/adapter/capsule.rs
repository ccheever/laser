impl Capsule {
    fn index(&self, tick: Tick) -> Option<usize> {
        let mut q = k::gr_lookup(grbindings::width(self.records.len())).unwrap();
        while q.more != 0 {
            let found = self.records[q.index as usize].tick;
            q = k::gr_lookup_answer(q, tick.0, found.0).unwrap();
        }
        (q.index != u32::MAX).then_some(q.index as usize)
    }
    pub(crate) fn record(&self, tick: Tick) -> Record {
        self.index(tick)
            .map(|i| self.records[i].clone())
            .unwrap_or(Record {
                tick,
                frames: vec![],
                hash: None,
                emitted: None,
                chain: 0,
            })
    }
    pub(crate) fn validate(&self, _options: &crate::codec::CodecOptions) -> Result<(), Error> {
        let mut reason = [0; 192];
        let delivery = exact_game_core::development::DELIVERY;
        let frame = crate::codec::frame_bytes(0,&self.pending);
        let pending = &frame[8..];
        let status = k::gr_pending_gate(pending, delivery, &mut reason).unwrap();
        if status != 0 {
            return Err(pending_error(status, &reason));
        }
        for event in self
            .records
            .iter()
            .flat_map(|r| r.frames.iter().flat_map(Frame::events))
        {
            let topic = match &event.kind {
                exact_game_core::InputKind::Message(m) => Some(m.topic.as_bytes()),
                _ => None,
            };
            let status = k::gr_input_gate(
                topic.is_some(),
                topic.unwrap_or_default(),
                delivery,
                &mut reason,
            )
            .unwrap();
            if status != 0 {
                return Err(pending_error(status, &reason));
            }
        }
        for i in 0.. {
            let slot = k::gr_inspect_slot(
                self.starting_save.is_some(),
                grbindings::width(self.checkpoints.len()),
                i,
            )
            .unwrap();
            let save = match slot {
                u32::MAX => break,
                x if x == u32::MAX - 1 => self.starting_save.as_ref().unwrap(),
                x => &self.checkpoints[x as usize].1,
            };
            crate::codec::saved(save,true)
                .map_err(|e| Error(crate::cause::load(e)))?;
        }
        let h = &self.header;
        let mut q = k::gr_validation(
            h.start_tick.0,
            h.end_tick.0,
            h.hash_every,
            !crate::fault!(_options, IgnoreFoldBound),
        )
        .unwrap();
        match q.code {
            915 => return Err(refusal::tick_range()),
            916 => return Err(refusal::hash_ceiling()),
            _ => {}
        }
        let ticks: Vec<_> = self.records.iter().map(|r| r.tick.0).collect();
        if !k::gr_ordered(&ticks).unwrap() {
            return Err(refusal::tick_order());
        }
        for r in &self.records {
            let ordinals: Vec<_> = r.frames.iter().map(Frame::ordinal).collect();
            if k::gr_record_order(h.start_tick.0, h.end_tick.0, r.tick.0, &ordinals).unwrap() != 0 {
                return Err(refusal::frame_order());
            }
            for f in &r.frames {
                f.validate()?;
                if k::gr_stamp(f.tick().0, r.tick.0).unwrap() != 0 {
                    return Err(refusal::frame_tick());
                }
            }
            q = k::gr_validate_record(
                &q,
                r.tick.0,
                h.hash_every,
                !r.frames.is_empty(),
                r.hash.is_some(),
                r.emitted.is_some(),
                r.chain,
            )
            .unwrap();
            if q.code != 0 {
                return Err(refusal::interval_facts());
            }
        }
        let pending: Vec<_> = self.pending.iter().map(|e| e.at.0).collect();
        match k::gr_validate_end(&q, h.end_tick.0, h.hash_every, &pending).unwrap() {
            918 => return Err(refusal::frame_order()),
            921 => return Err(refusal::missing_boundary()),
            _ => {}
        }
        while q.tick < h.end_tick.0 {
            let r = self.record(Tick(q.tick));
            let value = r.chained(q.chain);
            let stopped = false;
            #[cfg(test)]
            let stopped = if let Some(folds) = &_options.folds {
                folds.set(folds.get() + 1);
                _options.stop_after_folds == Some(folds.get())
            } else {
                stopped
            };
            q = k::gr_folded(&q, value, r.chain, r.hash.is_some(), false, stopped).unwrap();
            match q.code {
                922 => return Err(refusal::fold_stopped()),
                923 => return Err(refusal::chain_differs()),
                _ => {}
            }
        }
        crate::events::validate(
            &h.input_shapes,
            self.records
                .iter()
                .flat_map(|r| &r.frames)
                .flat_map(Frame::events),
        )
    }
    pub(crate) fn rechain(&mut self) -> u64 {
        self.original = None;
        let h = &self.header;
        let mut q = k::gr_validation(h.start_tick.0, h.end_tick.0, h.hash_every, true).unwrap();
        while q.tick < h.end_tick.0 {
            let tick = Tick(q.tick);
            let r = self.record(tick);
            q = k::gr_folded(
                &q,
                r.chained(q.chain),
                r.chain,
                r.hash.is_some(),
                true,
                false,
            )
            .unwrap();
            if let Some(i) = self.index(tick) {
                self.records[i].chain = q.write;
            }
        }
        q.chain
    }
}

fn pending_error(status: u32, reason: &[u8]) -> Error {
    let code = match status {
        760 => "E0760",
        761 => "E0761",
        _ => unreachable!("invalid canonical event list"),
    };
    let n = reason.iter().position(|&ch| ch == 0).unwrap();
    Error(Fragment::new(
        String::from_utf8(reason[..n].to_vec()).unwrap(),
        code,
        vec![],
    ))
}
