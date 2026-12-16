impl<T> Slots<T> {
    fn detach(&mut self, slot: usize) -> Option<T> {
        let token = gm_resources::gm_resources_abort(self.rows.get_mut(slot)?).unwrap();
        self.handles.get_mut(token.checked_sub(1)? as usize)?.take()
    }
    fn publish(&mut self, key: u64, object: T) -> Option<T> {
        let slot = self.edit(key, false);
        let old = gm_resources::gm_resources_commit(&mut self.rows[slot], key, slot as u32).unwrap();
        let previous = old.checked_sub(1).and_then(|i| self.handles[i as usize].take());
        self.handles[self.rows[slot].data as usize] = Some(object);
        previous
    }
    fn release(&mut self) {
        for slot in 0..self.rows.len() {
            drop(self.detach(slot));
        }
        self.rows.clear();
    }
}

impl<T> Drop for Slots<T> {
    fn drop(&mut self) {
        self.release();
    }
}

impl<T> Slots<T> {
    fn object_at(&self, slot: usize, key: u64) -> Option<&T> {
        let row = self.rows.get(slot)?;
        let input = gm_resource_tables::GmObject {
            kind: row.kind, index: row.index, data: row.data, native: row.native,
        };
        let at = gm_resource_tables::gm_resources_object(&input, key).unwrap();
        self.handles.get(at as usize)?.as_ref()
    }
}
