    fn charge_work(&self, event: u32, count: u64, extra: u64) {
        let mut totals = self.work.get();
        assert!(st_k::st_work(&mut totals, event, count, extra).unwrap());
        self.work.set(totals);
    }

    fn visit(&self) {
        self.charge_work(2, 1, 0);
    }
