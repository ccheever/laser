#[test]
fn lo_gate_vectors() {
    let mut cases = Vec::new();
    let fixture = include_str!("tests/budgets.rs");
    let rows = fixture.split("for (cpu, wall, success, passes) in [").nth(1).unwrap();
    for line in rows.split("] {").next().unwrap().trim().lines() {
        let cpu = line.trim().trim_start_matches('(').split(',').next().unwrap();
        cases.push(("row-000", cpu.parse::<u64>().unwrap(), 200_u64));
    }
    let mut seed = 271828_u64;
    for measured in [0, 1, 200, u64::MAX / 3, u64::MAX / 3 + 1, u64::MAX] {
        let at = measured.saturating_mul(3);
        for cpu in [at.saturating_sub(1), at, at.saturating_add(1), u64::MAX] {
            cases.push(("explicit", cpu, measured));
        }
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push(("row-001", seed, measured));
    }
    for name in ["default:", "default:x", "default", "defaultX", "Xdefault:", ""] {
        cases.push((name, 1, 0));
    }
    let mut answers = Vec::new();
    for (name, observed_ms, measured_ms) in cases {
        let miss = BudgetMiss {
            unit: name.into(), observed_ms, measured_ms, budget_ms: 200,
            deps_files: 0, confirmation: None,
        };
        answers.push(serde_json::json!(["stale",name,observed_ms,measured_ms,miss.stale_declaration()]));
    }
    fs::write(std::env::var("LO_GATE_VECTORS").unwrap(), serde_json::to_string_pretty(&answers).unwrap()+"\n").unwrap();
}
