// Exposed to the test harness only. Invoke the original private oracle
// to turn each edit sequence into complete ordered prefixes.
pub fn record_prefixes(script: &[Step]) {
    let mut oracle = Oracle {
        epoch: 1,
        prefixes: vec![Vec::new()],
        flushed: vec![0],
        corrupt: None,
    };
    let mut input = Vec::new();
    let mut answer = Vec::new();
    for step in script {
        if let Step::Commit(_, edits) | Step::Refuse(_, _, edits) | Step::Stale(_, edits) = step {
            for edit in edits {
                match edit {
                    Edit::Put(k, v) => {
                        input.push(0);
                        field(&mut input, k);
                        field(&mut input, v)
                    }
                    Edit::Delete(k) => {
                        input.push(1);
                        field(&mut input, k)
                    }
                }
            }
            input.push(2);
            oracle.include(edits);
            let rows = oracle.prefixes.last().unwrap();
            answer.extend((u32::try_from(rows.len()).unwrap()).to_le_bytes());
            for (k, v) in rows {
                field(&mut answer, k);
                field(&mut answer, v);
            }
        }
    }
    save(0, &input, &answer);
}
fn field(v: &mut Vec<u8>, data: &[u8]) {
    v.extend((u32::try_from(data.len()).unwrap()).to_le_bytes());
    v.extend(data);
}
fn save(tag: u8, input: &[u8], expected: &[u8]) {
    use std::io::Write;
    let mut record = vec![tag];
    field(&mut record, input);
    field(&mut record, expected);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("OBSERVED").unwrap())
        .unwrap()
        .write_all(&record)
        .unwrap();
}
pub fn record_result(r: Report, f: Option<&Finding>) {
    let mut input = Vec::new();
    for c in [r.script, r.recovery] {
        for pair in [c.exhaustive, c.sampled] {
            input.extend((pair.0 as u64).to_le_bytes());
            input.extend((pair.1 as u64).to_le_bytes());
        }
    }
    let mut want = Vec::new();
    for x in [
        r.exhaustive_points,
        r.exhaustive_states,
        r.sampled_points,
        r.sampled_states,
    ] {
        want.extend((x as u64).to_le_bytes());
    }
    save(1, &input, &want);
    if let Some(f) = f {
        let seed = f.line.split_whitespace().next().unwrap()[5..]
            .parse::<u64>()
            .unwrap();
        let mut b = seed.to_le_bytes().to_vec();
        b.push(f.rule as u8);
        // Keep the exact line emitted, including all nested branches.
        save(2, &b, f.line.as_bytes());
    }
}
