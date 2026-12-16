impl Capsule {
    pub(crate) fn parts(&self) -> Vec<Part> {
        use grbindings::ffi::*;
        let h = &self.header;
        let c = GrCapsule {
            start: h.start_tick.0,
            end: h.end_tick.0,
            every: h.hash_every,
            records: grbindings::width(self.records.len()),
            checkpoints: grbindings::width(self.checkpoints.len()),
            saved: self.starting_save.is_some() as u32,
            pending: grbindings::width(self.pending.len()),
            crashed: (self.crashed && !crate::fault!(self, CrashUnmarked)) as u32,
            original: self
                .original
                .as_ref()
                .map_or(u32::MAX, |v| grbindings::width(v.len())),
        };
        let mut q = gr_emit_start().unwrap();
        let mut out = vec![];
        while q.tag != 0 {
            let mut tag = q.tag as u16;
            let r = self.records.get(q.record_index as usize);
            let bytes = match tag {
                1 => scalar_bytes(tag, h.identity.logic, h.identity.content),
                2 => h.schema.clone(),
                3 => h.input_shapes.clone(),
                4 => scalar_bytes(tag, u64::from(h.tick_rate), 0),
                5 => scalar_bytes(tag, h.seed, 0),
                6 => scalar_bytes(tag, h.chance, 0),
                7 => h.initial_arguments.clone(),
                8 => scalar_bytes(tag, h.start_tick.0, 0),
                9 => scalar_bytes(tag, h.end_tick.0, 0),
                10 => scalar_bytes(tag, h.hash_every, 0),
                11 => scalar_bytes(tag, h.checkpoint_every, 0),
                12 => self.starting_save.clone().unwrap(),
                13 => scalar_bytes(tag, h.chain_version, 0),
                20 => scalar_bytes(tag, r.unwrap().tick.0, 0),
                21 => {
                    let f = &r.unwrap().frames[q.frame as usize];
                    tag = f.tag();
                    f.bytes()
                }
                23 => scalar_bytes(tag, r.unwrap().hash.unwrap(), 0),
                24 => scalar_bytes(tag, r.unwrap().emitted.unwrap(), 0),
                25 => scalar_bytes(tag, r.unwrap().chain, 0),
                30 => self.checkpoints[q.save as usize].1.clone(),
                40 => frame_bytes(0, &self.pending),
                41 => vec![],
                _ => unreachable!(),
            };
            out.push(Part {
                tag,
                required: q.required != 0,
                bytes,
            });
            q = gr_emit_next(
                &q,
                &c,
                r.map_or(0, |r| grbindings::width(r.frames.len())),
                r.is_some_and(|r| r.hash.is_some()),
                r.is_some_and(|r| r.emitted.is_some()),
            )
            .unwrap();
        }
        out
    }
}
