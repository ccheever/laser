pub(super) fn lo_chain_record(
    command: &str,
    bun: bool,
    mut check: impl FnMut(&LoStep, Option<&String>) -> bool,
) -> bool {
    use std::io::Write;
    let parsed = std::cell::OnceCell::new();
    let mut calls = Vec::new();
    let steps = || parsed.get_or_init(|| lo_parse(command)).as_deref();
    let result = lo_stock_chain(command, bun, steps, |step, file| {
        let i = steps()
            .unwrap()
            .iter()
            .position(|v| std::ptr::eq(v, step))
            .unwrap();
        let j = file.map_or(0, |s| {
            step.words.iter().position(|v| std::ptr::eq(v, s)).unwrap()
        });
        let reply = check(step, file);
        calls.push((((i + 1) as u64) << 32 | j as u64, reply));
        reply
    });
    if let Some(path) = std::env::var_os("LOOP_CHAIN_OBSERVATIONS") {
        let data = parsed.get().and_then(|v| v.as_ref()).map(|rows| {
            rows.iter()
                .map(|s| (&s.joined, &s.words))
                .collect::<Vec<_>>()
        });
        let row = (command, bun, parsed.get().is_some(), data, calls, result);
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        writeln!(f, "{}", serde_json::to_string(&row).unwrap()).unwrap();
    }
    result
}

#[test]
fn lo_chain_cases() {
    for (command, bun, fail) in lo_chain_inputs() {
        let mut count = 0;
        lo_chain_record(&command, bun, |_, _| {
            count += 1;
            count != fail
        });
    }
}
