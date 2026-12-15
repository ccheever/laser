impl Units {
    fn copy_costs(&self, mut visit: impl FnMut(&str, u64)) {
        use std::io::Write;
        let mut results = Vec::new();
        let initial = self.work.counts().steps;
        self.lo_stock_copies(|id, sum| {
            results.push((id.to_string(), sum));
            visit(id, sum);
        });
        let steps = self.work.counts().steps - initial;
        let Some(path) = std::env::var_os("LOOP_COPIES_OBSERVATIONS") else {
            return;
        };
        let (prices, keys, items, text) = lo_copy_data(self);
        let mut visits = Vec::new();
        let mut cursor = 0;
        for (id, sum) in results {
            while self.units[cursor].id != id {
                cursor += 1;
            }
            visits.extend([cursor as u64, sum]);
            cursor += 1;
        }
        let line = serde_json::to_string(&(prices, keys, items, text, steps, visits)).unwrap();
        let mut out = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        writeln!(out, "{line}").unwrap();
    }
}

#[test]
fn lo_copy_cases() {
    let mut seed = 0x9cad7218;
    for n in 0..=23 {
        for _ in 0..9 {
            lo_copy_sample(&mut seed, n).copy_costs(|_, _| {});
        }
    }
}
