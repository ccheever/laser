// Record each stock report with its catalog projection and work counts.
impl Units {
    pub(crate) fn budget_report_for(
        &self,
        mut rows: Option<&mut Vec<PricedPath>>,
    ) -> (BudgetDistribution, Vec<String>) {
        use std::io::Write;
        let before = self.work.counts();
        let mut priced = Vec::new();
        let wanted = rows.is_some();
        let result = self.lo_stock_report_for(wanted.then_some(&mut priced));
        let after = self.work.counts();
        let Some(path) = std::env::var_os("LOOP_REPORT_OBSERVATIONS") else {
            if let Some(rows) = rows.as_deref_mut() {
                rows.extend(priced);
            }
            return result;
        };
        let (words, text, inputs) = lo_report_catalog(self);
        let work = [
            after.steps - before.steps,
            after.path_checks - before.path_checks,
            after.projection_builds - before.projection_builds,
            after.closures - before.closures,
            after.dependency_edges - before.dependency_edges,
        ];
        let (d, errors) = &result;
        let line = serde_json::to_string(&(
            words,
            String::from_utf8(text).unwrap(),
            inputs,
            self.selection_margin_ms,
            wanted,
            (d.wide_ms, d.median_ms.to_bits(), d.count, work),
            &d.largest,
            errors,
            &priced,
        ))
        .unwrap();
        let mut out = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        writeln!(out, "{line}").unwrap();
        if let Some(rows) = rows.as_deref_mut() {
            rows.extend(priced);
        }
        result
    }
}

#[test]
fn lo_report_cases() {
    let mut seed = 0x7e90_2026_1215_0002u64;
    for i in 0..600u64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(i);
        let units = lo_report_sample(seed);
        if i % 2 == 0 {
            units.budget_report_for(Some(&mut Vec::new()));
        } else {
            units.budget_report();
        }
    }
}
