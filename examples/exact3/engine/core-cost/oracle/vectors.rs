use exact_core_cost::{drive::*, judge::*, *};
fn main() {
    for mask in 0..64 {
        let v: Vec<_> = [
            "open",
            "layout",
            "layout+scene",
            "acknowledge",
            BLOCKED,
            APPLICATION,
        ]
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(i, &s)| (s.to_owned(), i as u64 * 12345))
        .collect();
        println!("phase {mask} {}", by_kind(&v));
    }
    schedules();
    measured_inputs();
    for n in [1, 2, 3, 10, 24, 60, 100, 1000, 10000] {
        for (i, (s, op, law)) in rows_laws(n).into_iter().enumerate() {
            let code = match op {
                Op::Boot => 0,
                Op::Press(_) => 1,
                Op::Equal => 2,
                Op::One(_) => 3,
                Op::All => 4,
                Op::Insert(_) => 5,
                Op::Remove(_) => 6,
                Op::Move => 7,
                Op::Scroll => 8,
                Op::Parent => 9,
            };
            let at = match op {
                Op::Press(i) | Op::One(i) | Op::Insert(i) | Op::Remove(i) => i,
                _ => 0,
            };
            let data = body(n, op);
            println!(
                "row {n} {i} {} {code} {at} {} {} {} {}",
                s as u32,
                law as u32,
                rows_name(s, op, n),
                data.len(),
                hash(&data)
            );
        }
    }
}
fn hash(data: &[u8]) -> u32 {
    data.iter()
        .fold(0u32, |h, &c| h.wrapping_mul(31).wrapping_add(c as u32))
}
fn schedules() {
    let plan = decode(product::notes::BYTES);
    for n in [3, 24, 60] {
        for name in notes::SCHEDULES {
            let r = notes::schedule(core(&plan).unwrap(), name, n);
            let p = notes::schedule(product::notes::core(&plan), name, n);
            let class = notes::compare(&r, &p).unwrap();
            let urls = p.frames.iter().map(|(_, s)| s).collect::<Vec<_>>();
            println!(
                "schedule {n} {name} {class:?} {}",
                serde_json::json!([p.lines, urls])
            );
        }
    }
}
fn record_sample(name: &str, s: exact_engine_cost::Sample) {
    let labels: Vec<_> = s.phases.iter().map(|p| &p.0).collect();
    let frames: Vec<_> = s.frames.iter().map(|(t, u)| (t.items.len(), u)).collect();
    println!(
        "result {name} {}",
        serde_json::json!([
            labels,
            s.publications,
            s.bytes,
            s.body_bytes,
            s.changed,
            s.revisions,
            s.texts,
            s.url,
            frames
        ])
    );
}
fn measured_inputs() {
    let rows = decode(product::rows::BYTES);
    for op in Op::matrix(10) {
        let s = rows_op_with(
            product::rows::core(&rows),
            10,
            op,
            |_| {},
            &Options {
                blocked: true,
                ..Default::default()
            },
        );
        record_sample(&op.name(10), s);
    }
    let notes = decode(product::notes::BYTES);
    let make = || product::notes::core(&notes);
    for turn in NotesTurn::ALL {
        for s in notes_consecutive(make, 3, turn, 2, |k| k == 1) {
            record_sample(turn.name(), s);
        }
    }
    let mut marks = vec![];
    notes_phases(make(), 3, |name, _| marks.push(name.to_string()));
    println!("marks {marks:?}");
    let w = decode(product::window::BYTES);
    record_sample(
        "exchange",
        window_exchange_op(product::window::core(&w), 100, &Options::default()),
    );
    let mut c = vec![];
    rows_op(product::rows::core(&rows), 10, Op::Press(2), |e| {
        c.push(counts(e))
    });
    println!("delta {:?}", delta(&c[0], &c[1]));
}
