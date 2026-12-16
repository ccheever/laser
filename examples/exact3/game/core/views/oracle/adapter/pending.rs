// Both the ordered list and Epochs' index now live in the same world
// owner. A preview is an independent loan, safe across a later drain.
pub(crate) struct PendingBreaks(std::cell::RefCell<crate::pending::host::Session>);
impl Default for PendingBreaks {
    fn default() -> Self {
        let mut session = crate::pending::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(session.into())
    }
}
pub(crate) struct BreakLoan(Vec<Entity>);
impl std::ops::Deref for BreakLoan {
    type Target = Vec<Entity>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl PendingBreaks {
    pub(crate) fn notify(&mut self, entity: Entity) {
        self.insert(entity, true);
    }

    fn insert(&self, entity: Entity, indexed: bool) {
        let mut pending = self.0.borrow_mut();
        assert_eq!(
            pending.push(0, entity.index, entity.generation, indexed).unwrap(),
            1,
            "presentation break insertion"
        );
    }

    fn transfer(&self, take: bool) -> Vec<Entity> {
        let mut pending = self.0.borrow_mut();
        let size = pending.count(0).unwrap() as usize;
        let mut events = Vec::with_capacity(size);
        let mut dst = vec![0; size];
        assert_eq!(pending.transfer(0, take, &mut dst).unwrap(), 1, "break transfer");
        events.extend(dst.into_iter().map(|word| Entity {
            index: word as u32,
            generation: (word >> 32) as u32,
        }));
        events
    }

    pub(crate) fn borrow(&self) -> BreakLoan {
        BreakLoan(self.transfer(false))
    }

    pub(crate) fn take(&self) -> Vec<Entity> {
        self.transfer(true)
    }

    // Preserve the internal test's direct, unindexed Vec::push.
    #[cfg(test)]
    pub(crate) fn borrow_mut(&mut self) -> &mut Self {
        self
    }
    #[cfg(test)]
    pub(crate) fn push(&mut self, entity: Entity) {
        self.insert(entity, false);
    }
}
