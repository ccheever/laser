// The host lends the backing and converts the opaque Store handle.
// The descriptor, growth, row representation and drain belong to K.
#[derive(Default)]
pub(crate) struct PendingBreaks(Vec<u64>);

impl PendingBreaks {
    fn reserve(&mut self, n: usize) {
        let words = crate::gc::gc_pending_break_words(&self.0, n.try_into().unwrap()).unwrap();
        assert_ne!(words, 0, "pose break capacity exhausted");
        self.0.resize(words as usize, 0);
    }

    fn append(&mut self, entity: Entity) {
        assert!(crate::gc::gc_pending_break_push(
            &mut self.0, entity.index, entity.generation,
        ).unwrap());
    }

    pub(crate) fn push(&mut self, entity: Entity) {
        self.reserve(1);
        self.append(entity);
    }

    pub(crate) fn extend(&mut self, batch: &[Entity]) {
        self.reserve(batch.len());
        for &entity in batch {
            self.append(entity);
        }
    }

    fn take(&mut self) -> u32 {
        let n = crate::gc::gc_pending_break_take(&mut self.0).unwrap();
        assert_ne!(n, u32::MAX);
        n
    }

    pub(crate) fn clear(&mut self) { self.take(); }

    pub(crate) fn drain(&mut self, _: std::ops::RangeFull) -> impl Iterator<Item = Entity> + '_ {
        (0..self.take()).map(move |i| {
            let e = crate::gc::gc_pending_break_entity(&self.0, i).unwrap();
            Entity { index: e.index, generation: e.generation }
        })
    }
}
