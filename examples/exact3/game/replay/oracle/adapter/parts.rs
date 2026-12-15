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
            original: self.original.as_ref().map_or(u32::MAX, |v| grbindings::width(v.len())),
        };
        let mut q = gr_emit_start().unwrap();
        let mut out = vec![];
        while q.tag != 0 {
            let mut tag = q.tag as u16;
            let r = self.records.get(q.record_index as usize);
            let bytes = match tag {
                1 => data::encode(&h.identity),
                2 => h.schema.clone(),
                3 => h.input_shapes.clone(),
                4 => data::encode(&h.tick_rate),
                5 => data::encode(&h.seed),
                6 => data::encode(&h.chance),
                7 => h.initial_arguments.clone(),
                8 => data::encode(&h.start_tick),
                9 => data::encode(&h.end_tick),
                10 => data::encode(&h.hash_every),
                11 => data::encode(&h.checkpoint_every),
                12 => self.starting_save.clone().unwrap(),
                13 => data::encode(&h.chain_version),
                20 => data::encode(&r.unwrap().tick),
                21 => {
                    let f = &r.unwrap().frames[q.frame as usize];
                    tag = f.tag();
                    f.bytes()
                }
                23 => data::encode(&r.unwrap().hash.unwrap()),
                24 => data::encode(&r.unwrap().emitted.unwrap()),
                25 => data::encode(&r.unwrap().chain),
                30 => self.checkpoints[q.save as usize].1.clone(),
                40 => data::encode(&FrameData(0, self.pending.clone())),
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
