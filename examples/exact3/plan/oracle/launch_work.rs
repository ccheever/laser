// Included only in launch_set. Snapshot counters before doing any I/O.
pub fn work(kind: u8, plan: &Plan, set: &exact_plan::launch_set::LaunchSet, a: u64, b: u64) {
    let mut row = Fields::default();
    row.0.push(kind);
    row.blob(&plan.encode());
    for n in set.visits { row.word(n); }
    for n in super::bound(plan) { row.word(n); }
    row.0.extend(a.to_le_bytes());
    row.0.extend(b.to_le_bytes());
    let mut f = std::fs::OpenOptions::new()
        .create(true).append(true).open("costs.dat").unwrap();
    f.write_all(&row.0).unwrap();
}
