impl LocalCalls {
    fn trace_table(&self) -> Vec<u8> {
        let mut frames = Vec::new();
        let mut table = vec![self.serial, self.active.len() as u64, 0, self.activation, 0];
        for (&id, cap) in &self.active {
            let frame = self
                .pending
                .iter()
                .find(|r| r.0 == id)
                .map_or(&[][..], |r| r.1.as_slice());
            let seq = self.sequences.get(&id);
            let (script, request) = self.continuations.get(&id).copied().unwrap_or_default();
            table.extend([
                id,
                cap.ticket(),
                seq.is_some() as u64,
                seq.copied().unwrap_or_default(),
                frames.len() as u64,
                frame.len() as u64,
                script,
                request,
            ]);
            frames.extend_from_slice(frame);
        }
        table[2] = frames.len() as u64;
        let mut b = crate::ah_trace::words(&table);
        b.extend(frames);
        b
    }
}
impl Session {
    pub fn publish_local_sample(&mut self, id: u64, sequence: u64, bytes: &[u8]) -> bool {
        let mut x = crate::ah_trace::words(&[id, sequence]);
        x.extend(self.local_calls.trace_table());
        let mut passed = false;
        let accepted = self.trace_sample(id, sequence, bytes, &mut passed);
        let seq = self
            .local_calls
            .sequences
            .get(&id)
            .copied()
            .unwrap_or_default();
        crate::ah_trace::emit(
            42,
            &x,
            &crate::ah_trace::words(&[passed as u64, accepted as u64, seq]),
        );
        accepted
    }
    fn trace_consume(&mut self, id: u64) -> Option<Capability> {
        let mut x = id.to_le_bytes().to_vec();
        x.extend(self.local_calls.trace_table());
        let cap = self.local_calls.active.remove(&id);
        let mut expected = Vec::new();
        if let Some(c) = cap.as_ref() {
            let (script, request) = self
                .local_calls
                .continuations
                .get(&id)
                .copied()
                .unwrap_or_default();
            expected = crate::ah_trace::words(&[c.ticket(), script, request]);
        }
        crate::ah_trace::emit(43, &x, &expected);
        cap
    }
}

fn trace_name<'a>(names: impl Iterator<Item = &'a str>, target: &str, expected: Option<usize>) {
    let mut b = (target.len() as u32).to_le_bytes().to_vec();
    b.extend(target.as_bytes());
    for name in names {
        b.extend((name.len() as u32).to_le_bytes());
        b.extend(name.as_bytes());
    }
    crate::ah_trace::emit(
        44,
        &b,
        &expected.map_or(u64::MAX, |i| i as u64).to_le_bytes(),
    );
}
