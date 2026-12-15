// Wrap each judge callback to observe the reading before the unmodified
// judge consumes it. Replay each distinct group once in Pilot.
fn judge_rows(mut reader: impl FnMut(Subject, Op, usize) -> Reading) -> Vec<String> {
    let mut group = vec![];
    exact_core_cost::judge::judge_rows(|s, op, n| {
        let r = reader(s, op, n);
        group.push(r.clone());
        if group.len() == 4 {
            let l = rows_laws(n)
                .into_iter()
                .find(|&(subject, o, _)| subject == s && op.name(n) == o.name(n))
                .unwrap()
                .2;
            let shown = s != Subject::Window || matches!(op, Op::One(0));
            record(l, DECODE, &group, shown);
            group.clear();
        }
        r
    })
}
fn judge_notes(mut reader: impl FnMut(usize, usize) -> Reading) -> Vec<String> {
    let mut group = vec![];
    exact_core_cost::judge::judge_notes(|turn, n| {
        let r = reader(turn, n);
        group.push(r.clone());
        if group.len() == 4 {
            record(NOTES[turn - 1].2, NOTES_DECODE, &group, true);
            group.clear();
        }
        r
    })
}
fn record(l: Law, allowance: f64, rs: &[Reading], shown: bool) {
    use std::io::Write;
    let mut input = vec![];
    for v in rs {
        input.extend([
            v.work.to_bits(),
            v.input.to_bits(),
            v.acknowledge.to_bits(),
            v.bytes as u64,
            v.revisions as u64,
            v.attempts.len() as u64,
        ]);
        for a in &v.attempts {
            input.extend([a.instructions.to_bits(), a.changed as u64, a.blocked as u64]);
        }
    }
    let errors = brackets("operation", l, allowance, rs, shown);
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("CC_EVENTS").unwrap())
        .unwrap();
    writeln!(
        f,
        "{}",
        serde_json::json!([l as u32, allowance, shown, input, errors])
    )
    .unwrap();
}
