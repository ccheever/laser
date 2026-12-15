// Independently re-evaluate the committed trace with the pinned Rust bodies.
// The live tests can finish their child jobs in a different order each run.
#[test]
fn loop_frozen() {
    use serde_json::Value;
    let input = std::fs::read_to_string(std::env::var_os("LOOP_FROZEN").unwrap()).unwrap();
    let number = |x: &Value| x.as_u64().unwrap();
    let indices = |x: &Value| serde_json::from_value::<Vec<usize>>(x.clone()).unwrap();
    for (line, text) in input.lines().enumerate() {
        let (_, row): (Option<String>, Vec<Value>) = serde_json::from_str(text).unwrap();
        let kind = row[0].as_str().unwrap();
        let words: Vec<u64> = serde_json::from_value(row[1].clone()).unwrap();
        if kind == "defaults" {
            assert_eq!(Packet::jobs(&[Job::default()]).words, words);
            assert_eq!(row[2], EARLY_TARGET);
            continue;
        }
        let names: Vec<u64> = serde_json::from_value(row[2].clone()).unwrap();
        let bytes = row[3].as_str().unwrap();
        let range = |span: u64| {
            let start = (span >> 32) as usize;
            start..start + (span as u32 as usize)
        };
        let name = |span| bytes[range(span)].to_owned();
        let list = |span| names[range(span)].iter().copied().map(name).collect();
        if kind == "deps" {
            assert_eq!(words.len() % 2, 0);
            let mut units: Vec<_> = words
                .chunks_exact(2)
                .map(|w| {
                    let mut unit = Unit::default();
                    unit.publishes = (w[0] != u64::MAX).then(|| name(w[0]));
                    unit.prebuilt = list(w[1]);
                    unit
                })
                .collect();
            let edges =
                std::panic::catch_unwind(|| stock_publisher_dependencies(units.iter().map(Some)));
            if row[4].is_object() {
                assert!(edges.is_err());
                units[0].prebuilt.pop().unwrap();
                let prefix = stock_publisher_dependencies(units.iter().map(Some));
                assert_eq!(row[4]["prefix"], serde_json::json!(prefix[0]));
            } else {
                assert_eq!(
                    serde_json::json!(edges.unwrap()),
                    row[4],
                    "row {}",
                    line + 1
                );
            }
            continue;
        }
        assert_eq!(words.len() % 9, 0);
        let jobs: Vec<_> = words
            .chunks_exact(9)
            .map(|w| Job {
                seconds: f64::from_bits(w[0]),
                quiet: w[1] != 0,
                publishes: w[2] != 0,
                simulator_slots: w[3] as usize,
                pools: Pools {
                    simulator: w[4] as usize,
                    browser: w[5] as usize,
                    early_target: w[6] as usize,
                },
                exclusive: list(w[7]),
                reads: list(w[8]),
                ..Job::default()
            })
            .collect();
        if kind == "resource" {
            let r = row[4].as_str().unwrap();
            assert_eq!(row[5], serde_json::json!(jobs[0].pools.limit(r)));
            assert_eq!(row[6], serde_json::json!(jobs[0].slots(r)));
            assert_eq!(
                row[7],
                serde_json::json!(jobs[0].reserved_simulator_slots())
            );
            continue;
        }
        assert_eq!(kind, "scan");
        let (pending, active) = (indices(&row[4]), indices(&row[5]));
        let extra = row[6].as_bool().unwrap();
        let credit = number(&row[9]);
        let eval = |limit| {
            let mut visits = 0u64;
            let selected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                stock_next_counted(&jobs, &pending, &active, extra, || {
                    visits += 1;
                    visits <= limit
                })
            }));
            (selected, visits)
        };
        let (selected, visits) = eval(credit);
        let status = if selected.is_err() {
            2
        } else {
            u64::from(visits > credit)
        };
        let answer = selected.unwrap_or(None).map(index).unwrap_or(u32::MAX);
        assert_eq!(
            (
                visits,
                answer as u64,
                credit.saturating_sub(visits),
                status,
                eval(u64::MAX).1
            ),
            (
                number(&row[7]),
                number(&row[8]),
                number(&row[10]),
                number(&row[11]),
                number(&row[13])
            ),
            "row {}",
            line + 1
        );
    }
}
