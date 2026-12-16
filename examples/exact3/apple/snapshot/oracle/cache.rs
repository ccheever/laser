// The caller backs the borrowed buffers. K commits the root prefix,
// invalidates both orders and distinguishes a miss from an empty hit.
impl Held {
    fn release_to_cache(&self, live: bool, len: usize) {
        let mut state = [self.published.get()];
        assert!(k::apple_snapshot_retain(&mut state, live, len.try_into().unwrap()).unwrap());
        self.published.set(state[0]);
        self.mirror_cache();
    }
    fn mirror_cache(&self) {
        // The unchanged private title test reads these fields directly.
        #[cfg(test)] {
            let bits = self.published.get().ready;
            self.order_ready.set(bits & 1 != 0);
            self.all_ready.set(bits & 2 != 0);
        }
    }
    fn publish(&mut self, revision: &Revision, candidate: Forest) {
        let mut state = [self.published.get()];
        let mut roots = vec![0; revision.header.roots as usize];
        let entries: Vec<_> = self.scene.entries().iter().map(|(e, _)| *e).collect();
        assert!(k::apple_snapshot_publish(&mut state,
            core::ptr::from_ref(&self.scene).addr() as u64,
            core::ptr::from_ref(&self.grid).addr() as u64,
            &revision.children, revision.header.roots,
            entries.len().try_into().unwrap(), &mut roots).unwrap());
        self.shot = candidate;
        self.roots = roots;
        self.entries = entries;
        self.published.set(state[0]);
        self.mirror_cache();
    }
    fn cached_order(&self, live: bool) -> &[u32] {
        let slot = if live { &self.order } else { &self.all };
        let length = k::apple_snapshot_cached(&[self.published.get()], live).unwrap();
        if length == -1 {
            let hidden = if live {
                self.shot.rows[8..].chunks_exact(8)
                    .map(|row| self.scene.inert(row[0]) as u32).collect()
            } else { Vec::new() };
            let values = self.shot.order(&hidden);
            let n = values.len();
            // Single-threaded Held. Write only a missing cache. Existing
            // pointers to the other cache stay valid until the next apply.
            unsafe { *slot.get() = values };
            self.release_to_cache(live, n);
        }
        let count = if length == -1 {
            k::apple_snapshot_cached(&[self.published.get()], live).unwrap()
        } else { length };
        unsafe { &(&*slot.get())[..usize::try_from(count).unwrap()] }
    }
}
impl Held {
    pub(super) fn accessible(&self) -> Vec<u32> {
        let order=self.ensure_order();
        let roles:Vec<_>=order.iter().map(|&id|
            self.scene.role(id).map_or(u32::MAX, |role| role as u32)).collect();
        let mut ids=vec![0;order.len()];
        let n=k::apple_snapshot_accessible(&[self.published.get()],order,&roles,
            Role::None as u32,&mut ids).unwrap();
        ids.truncate(usize::try_from(n).unwrap());
        ids
    }
    pub(super) fn copy_bytes(required:usize,capacity:usize) -> usize {
        k::apple_snapshot_copy_bytes(required as u64,capacity as u64).unwrap() as usize
    }
}
