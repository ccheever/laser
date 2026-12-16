fn lo_event_log(
    units: &Units,
    paths: &Paths<'_>,
    all: &Range<usize>,
    cases: &Cases<'_>,
    observed: Vec<Vec<u64>>,
    kinds: Vec<u32>,
    steps: u64,
    checks: u64,
) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_ENDPOINTS_OBSERVATIONS") else {
        return;
    };
    let (rows, keys, owners, text) = lo_event_inputs(units, paths, |i, _, _, _, out| {
        out.extend_from_slice(&observed[i])
    });
    let mut result = vec![steps, checks, 0, 0];
    let mut events = Vec::new();
    for bucket in &cases.events {
        for &(i, enter) in bucket {
            events.push((i as u64) * 2 + enter as u64);
        }
        result.push(events.len() as u64);
    }
    result[2] = events.len() as u64;
    let line = serde_json::to_string(&(
        all.end,
        paths.names.len(),
        rows,
        keys,
        owners,
        text,
        kinds,
        result,
        events,
    ))
    .unwrap();
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(out, "{line}").unwrap();
}

#[test]
fn lo_event_cases() {
    let mut seed = 0x9cad357016;
    for n in 0..=23 {
        for _ in 0..8 {
            let (units, paths, all) = lo_event_sample(&mut seed, n);
            units.lo_event_ref(paths, all);
        }
    }
    let empty = lo_empty();
    empty.lo_event_ref(Paths::default(), 0..0);
}
