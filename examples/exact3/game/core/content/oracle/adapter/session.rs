impl Session {
    fn queue(&mut self, at: Tick, id: u64, value: Resolved) {
        // Only lend capacity. K chooses the root, moves the sorted rows
        // and keeps the free slots in the cells outside its window.
        if self.window.end - self.window.first == self.rows.len() as u32 {
            self.rows.push(Default::default());
            self.roots.push(None);
        }
        let root = k::gc_content_offer(
            &mut self.window,
            &mut self.rows,
            at.0,
            id,
            value.digest,
            value.slot.try_into().unwrap(),
        )
        .unwrap();
        let held = &mut self.roots[root as usize];
        assert!(held.is_none());
        *held = Some(value.value);
    }
    fn reuse(
        &self,
        id: u64,
        digest: u64,
        initial: &[k::GcContentQueued],
        values: &[Resolved],
        duplicate: bool,
    ) -> Option<Resolved> {
        let r =
            k::gc_content_latest(self.window, &self.rows, initial, id, digest, duplicate).unwrap();
        let value = match r.kind {
            0 => return None,
            1 => self.roots[r.root as usize].as_ref().unwrap(),
            2 => &values[r.root as usize].value,
            _ => unreachable!(),
        };
        Some(Resolved {
            slot: r.slot as usize,
            digest: r.digest,
            value: value.clone(),
        })
    }
}
