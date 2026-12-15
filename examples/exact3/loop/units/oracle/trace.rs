impl Active<'_> {
    fn apply(&mut self, position: usize, (index, entering): Event) {
        self.stock_apply(position, (index, entering));
        let (start, depth) = self.rows.get(&index).copied().unwrap_or_default();
        self.observed.push([
            position as u64,
            index as u64,
            entering as u64,
            self.sum,
            start as u64,
            depth as u64,
            self.coverage[index] as u64,
        ]);
    }
}

impl Drop for Active<'_> {
    fn drop(&mut self) {
        use std::io::Write;
        if let Some(path) = std::env::var_os("LOOP_PRICE_OBSERVATIONS") {
            let (rows, text) = lo_rows(self.units);
            let mut out = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)
                .unwrap();
            let line = serde_json::to_string(&(rows, text, &self.observed)).unwrap();
            writeln!(out, "{line}").unwrap();
        }
    }
}

#[test]
fn lo_price_cases() {
    let mut units = lo_empty();
    let mut seed = 0x5ca11ab1eu64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    for n in 0..=17 {
        units.units.clear();
        for i in 0..n {
            let parts = [
                "a", "aa", "a\0", "é", "a", "", "aa", "a", "a", "aaa", "a", "aa", "b",
            ];
            let k = i % parts.len();
            let prepare = match k {
                2 | 4 => Some("".into()),
                5 | 7 => Some("é".into()),
                6 | 9 => Some("éy".into()),
                10 | 11 => Some("éx".into()),
                _ => None,
            };
            units.units.push(super::Unit {
                check: parts[k].into(),
                prepare,
                measured_ms: (i % 3 != 0).then_some((i * 253) as u64),
                budget_ms: Some((i * 341 + 1) as u64),
                ..Default::default()
            });
        }
        let mut active = Active::new(&units);
        if n == 0 {
            continue;
        }
        let mut depth = vec![0usize; n];
        for i in 0..n {
            active.apply(0, (i, true));
            depth[i] = 1;
        }
        for i in 1..=24 {
            let at = draw() as usize % n;
            let enter = depth[at] == 0 || draw() % 2 == 0;
            active.apply(i, (at, enter));
            if enter {
                depth[at] += 1
            } else {
                depth[at] -= 1
            }
        }
        for i in (0..n).rev() {
            for _ in 0..depth[i] {
                active.apply(25, (i, false));
            }
        }
    }
    // A real zero price overrides a nonzero fallback. All four members
    // share one command whose range covers the root of the maximum tree.
    units.units.clear();
    for measured in [7, 0, 3, 0] {
        units.units.push(super::Unit {
            check: "same".into(),
            measured_ms: Some(measured),
            budget_ms: Some(19),
            ..Default::default()
        });
    }
    let mut active = Active::new(&units);
    for i in 0..4 {
        active.apply(i, (i, true));
    }
    for i in (0..4).rev() {
        active.apply(9 - i, (i, false));
    }
}
