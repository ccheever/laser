// Units::budget_report_for through K. The adapter converts the catalog,
// lends storage, retries a short loan and returns K's answer unchanged.
fn lo_report_port(
    units: &Units,
    mut rows: Option<&mut Vec<PricedPath>>,
) -> (BudgetDistribution, Vec<String>) {
    #[cfg(any(test, debug_assertions))]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("report") {
        let empty = BudgetDistribution { largest: Vec::new(), median_ms: 0.0, count: 0, wide_ms: 0 };
        return (empty, Vec::new());
    }
    let (words, text, inputs) = lo_report_catalog(units);
    let n = units.units.len();
    let mut a = vec![0u64; 5 * n];
    let mut g = vec![0u8; n];
    let mut scratch = [vec![0u64; 64 * n + 64], vec![0u64; 64 * n + 64], vec![0u64; 64 * n + 64]];
    let mut e = vec![0u64; 1 + 8 * n];
    let mut f = vec![0u64; 16 * n + 16];
    let mut result = vec![0u64; 64 + 4 * n];
    let mut priced = vec![0u64; if rows.is_some() { 64 * n + 64 } else { 0 }];
    let mut dst = vec![0u8; 4096];
    loop {
        let [b, c, d] = &mut scratch;
        let status = super::lo_port::ffi::lo_units_report(
            &words,
            &text,
            &inputs,
            units.selection_margin_ms,
            rows.is_some(),
            cfg!(debug_assertions),
            &mut a,
            &mut g,
            b,
            c,
            d,
            &mut e,
            &mut f,
            &mut result,
            &mut priced,
            &mut dst,
        )
        .unwrap();
        if status == 0 {
            break;
        }
        assert_eq!(status >> 56, 0x80, "budget report failed: {status:#x}");
        let need = (status & 0xffff_ffff_ffff) as usize;
        match (status >> 48) & 0xff {
            1 => a.resize(need, 0),
            2 => g.resize(need, 0),
            3 => scratch[0].resize(need, 0),
            4 => scratch[1].resize(need, 0),
            5 => scratch[2].resize(need, 0),
            6 => e.resize(need, 0),
            7 => f.resize(need, 0),
            8 => result.resize(need, 0),
            9 => priced.resize(need, 0),
            10 => dst.resize(need, 0),
            loan => panic!("budget report loan {loan}"),
        }
    }
    let string = |bytes: &[u8], word: u64| {
        let start = (word >> 32) as usize;
        String::from_utf8(bytes[start..start + word as u32 as usize].to_vec()).unwrap()
    };
    count_selection!(units.work.steps(result[6]));
    count_selection!(units.work.path_checks(result[7]));
    count_selection!(units.work.projection_builds(result[8]));
    count_selection!(units.work.closures(result[9]));
    count_selection!(units.work.dependency_edges(result[10]));
    let leaders = result[3] as usize;
    let largest = (0..leaders)
        .map(|j| (string(&text, result[11 + 2 * j]), result[12 + 2 * j]))
        .collect();
    let at = 11 + 2 * leaders;
    let errors = result[at..at + result[4] as usize].iter().map(|&w| string(&dst, w)).collect();
    if let Some(rows) = rows.as_deref_mut() {
        let mut i = 0;
        while i < result[5] as usize {
            let active = priced[i + 2] as usize;
            let selected = priced[i + 3..i + 3 + active].iter().map(|&x| x as usize).collect();
            rows.push((string(&text, priced[i]), priced[i + 1], selected));
            i += 3 + active;
        }
    }
    let distribution = BudgetDistribution {
        largest,
        median_ms: f64::from_bits(result[1]),
        count: result[2] as usize,
        wide_ms: result[0],
    };
    (distribution, errors)
}
