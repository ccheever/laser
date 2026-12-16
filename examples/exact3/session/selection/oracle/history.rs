// Compiled inside state::selection so the oracle can exercise private edits.
fn selection_history_vectors() -> String {
    use exact_session_host::selection::{Identity, Place};
    use std::fmt::Write;
    let mut rows = History::default();
    let mut out = String::new();
    let mut seed = 87243u32;
    let mut points = vec![(0, 0), (1, 0), (1, 0), (1, 2), (1, 10), (2, 10)];
    for _ in 0..6 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        points.push((3 + (seed % 10) as usize, (seed >> 8) as usize));
    }
    points.sort();
    points.push((usize::MAX, usize::MAX));
    for (i, &at) in points.iter().enumerate() {
        let id = (i % 3 != 1).then(|| Identity {
            place: Place { file: "app.contract".into(), start: i as u32, end: 90 },
            revision: "a".into(), keys: vec!["é".into()], anchor: None,
            use_id: (i % 2 == 0).then_some(0), call: None, enclosing: None,
        });
        let bytes = format!("{id:?}").as_bytes().iter().map(|x| format!("{x:02x}")).collect::<String>();
        let graph = (i % 3 == 0).then(|| "graph".to_owned());
        rows.push(at, id, graph.clone(), None);
        let ticket = rows.current().map_or(0, |_| i+1);
        writeln!(out,"[{}, {}, {}, \"{}\", {}, {}]",at.0,at.1,ticket,bytes,graph.is_some(),rows.0[i].digest).unwrap();
    }
    for (i, at) in points.into_iter().chain([(0,1),(1,3),(1,11),(3,0)]).enumerate() {
        let n = i % (rows.len()+1);
        let checkpoint = rows.checkpoint((12, if n%2==0 {0} else {83}), n);
        let membership = (0..=rows.len()+1).map(|c| rows.includes(at,c)).collect::<Vec<_>>();
        writeln!(out,"[{}, {}, {}, {:?}, {}, \"{}\"]",at.0,at.1,rows.before(at),membership,n,checkpoint).unwrap();
    }
    for n in [20,11,7,2,1,0] {
        rows.truncate(n);
        writeln!(out,"[{}, {}, {}]", n, rows.len(), rows.current().is_some()).unwrap();
    }
    out
}

#[test]
fn selection_oracle_history() {
    std::fs::write(std::env::var("SES_HISTORY").unwrap(), selection_history_vectors()).unwrap();
}
