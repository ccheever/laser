#[test]
fn lo_process_vectors() {
    use serde_json::json;
    let mut rows = Vec::new();
    let script = include_str!("process_tests.rs");
    let names = script.split("#[test]").nth(1).unwrap().lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix("\","));
    let mut seed = 3701_u32;
    for name in names.chain(["", "CARGO_TARGET_RUNNER", "CARGO_TARGET__RUNNER",
        "CARGO_TARGET__RUSTDOCFLAGS", "CARGO_TARGET__RUSTFLAGS", "CARGO_TERM_",
        "CARGO_BUILD_RUSTC", "RUSTC_", "RUSTDOC_", "CARGO_PROFILE_", "CARGO_TARGET_",
        "CARGO_BUILD_RUSTDOCFLAGS", "CARGO_TARGET_RUNNER_suffix"]) {
        for n in [name, &format!("{name}x"), &format!("x{name}"), &name[..name.len().saturating_sub(1)]] {
            rows.push(json!(["scrub", n, scrubbed(n)]));
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = format!("CARGO_TARGET_{seed}_{name}");
        rows.push(json!(["scrub", n, scrubbed(&n)]));
    }
    for s in ["", "budget-exceeded", "interrupted", MACHINE_LIMIT, "machine-limit",
        "budget-exceede", "interrupte", "unknown", "xinterrupted", "xbudget-exceeded"] {
        for log in [s.to_string(), format!("{s}: try again")] {
            let converted = command_output(Err(log.clone())).is_ok_and(|o| o.timed_out
                && !o.success && o.code.is_none() && o.log == log && o.elapsed_ms == 0 && o.cpu_ms == 0);
            rows.push(json!(["reason", log, stopped(&log) as u32 + converted as u32]));
        }
    }
    for s in ["", "a", "é🙂x", "𐀀€\n", "e\u{301}x", "tail\0end"] {
        for n in 0..=s.len()+1 {
            rows.push(json!(["tail", s, n, s.len()-tail(s,n).len()]));
        }
    }
    std::fs::write(std::env::var("LO_VECTORS").unwrap(),
        serde_json::to_string_pretty(&rows).unwrap()).unwrap();
}
