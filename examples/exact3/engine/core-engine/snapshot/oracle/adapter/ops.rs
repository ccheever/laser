    // StyleTree still accepts a contiguous Rust borrow. Each argument
    // is moved once, in the batch order returned by CeSnapshotMount.
    pub(super) fn emit(&mut self, op: Op) -> Build<()> {
        let id = lend(&mut self.payloads, Some(op))?;
        accepted(self.sites.k.borrow_mut().append_op(0, id))
    }

    pub(super) fn batch(&mut self) -> Build<Vec<Op>> {
        let mut k = self.sites.k.borrow_mut();
        let mut handles = vec![0; storage(k.pending(0))? as usize];
        accepted(k.batch(0, &mut handles))?;
        handles
            .into_iter()
            .map(|id| {
                id.checked_sub(1)
                    .and_then(|i| self.payloads.get_mut(i as usize))
                    .and_then(Option::take)
                    .ok_or_else(|| "invalid snapshot operation handle".into())
            })
            .collect()
    }
