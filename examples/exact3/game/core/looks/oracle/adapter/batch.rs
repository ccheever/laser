    fn record(&mut self, slot: usize, removed: Option<&dyn std::any::Any>) {
        let mut item = gc::GcLooksPending::default();
        match gc::gc_looks_enqueue(&mut self.batch, &mut item, slot as u64, removed.is_some()).unwrap() {
            1 => (),
            2 => self.withdrawals.push(removed.unwrap().downcast_ref::<Published>().unwrap().0.name()),
            _ => unreachable!(),
        }
        self.pending.push(item);
    }
    fn publish(&mut self, looks: &crate::Looks, serial: u64) {
        loop {
            let base = self.batch.cursor / u32::MAX as u64 * u32::MAX as u64;
            let rows = &self.pending[base as usize..];
            let item = gc::gc_looks_dequeue(&mut self.batch, &rows[..rows.len().min(u32::MAX as usize)], base).unwrap();
            let change = match item.action {
                1 => {
                    let value = looks.projected_value(item.slot as usize);
                    PublicationChange::stated(value.downcast_ref::<Published>().unwrap().0.clone())
                }
                2 => PublicationChange::withdrawn(self.withdrawals[item.slot as usize]),
                3 => break,
                _ => unreachable!(),
            };
            self.record(serial, change);
        }
        self.pending.clear();
        self.withdrawals.clear();
    }
