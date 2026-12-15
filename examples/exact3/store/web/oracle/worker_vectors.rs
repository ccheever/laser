fn worker_vectors() {
    use crate::space::literal;
    let mut store = example();
    let mut i = 0;
    for frozen in [0, 9, 10, 11, 15] {
        for live in [0, 9, 10, 11, 12] {
            store.store.options.freeze_bytes = 10;
            store.store.log.record_bytes = live;
            store.store.frozen_records = frozen;
            case("runflush", i);
            i += 1;
            println!(
                "\treturn sw_worker_records(frozen: {frozen}, live: {live}, limit: 10)=={}",
                store.flush_records().unwrap_or_default()
            );
        }
    }
    for i in 0..64 {
        let mut native = example();
        let s = &mut native.store;
        let p = native.parts.as_mut().unwrap();
        let frozen = i & 1 != 0;
        if frozen {
            s.state.frozen = Some(2);
        }
        let pressed = i & 2 != 0;
        s.pressed = pressed;
        let end = UNIT + u64::from(i & 4 != 0);
        s.log.end = end;
        let due = i & 8 != 0;
        s.options.freeze_bytes = 10;
        s.log.record_bytes = if due { 11 } else { 10 };
        let finished = i & 16 != 0;
        s.requests.finished = if finished { vec![1, 31] } else { vec![] };
        let tails = i & 32 != 0;
        p.tails = tails.then_some(22);
        let stage = p.staging_due(frozen);
        let owes = native.owes(native.parts.as_ref().unwrap());
        case("runowed", i);
        println!("\treturn sw_worker_owed(frozen: {frozen}, held: false, due: {due}, pressed: {pressed}, finished: {finished}, merge: false, tails: {tails}, stage: {stage}, relocate: false, clean: false, end: {end})=={owes}");
    }
    let mut i = 0;
    for frozen in [false, true] {
        for many in [false, true] {
            for mode in 0..4 {
                for extent in [0, 1] {
                    let mut native = example();
                    let s = &mut native.store;
                    let p = native.parts.as_mut().unwrap();
                    if many {
                        p.tails = Some(99);
                        for j in 99..164 {
                            p.files.insert(j, RunFile::stated(j, 121, 64, 1));
                            p.lengths.borrow_mut().insert(j, 64);
                        }
                    }
                    if frozen {
                        s.files.get_mut().bytes.borrow_mut().insert(s.ahead,Vec::new());
                        assert!(write::freeze(s).unwrap());
                    }
                    let pressed = mode == 1;
                    let force = mode == 2;
                    let due = mode == 3;
                    let stage = p.staging_due(frozen);
                    let end = UNIT + extent;
                    s.log.end = end;
                    s.options.freeze_bytes = 10;
                    s.log.record_bytes = if due { 11 } else { 10 };
                    s.pressed = pressed;
                    s.requests.needed.clear();
                    s.requests.finished = vec![1, 31];
                    let ahead = s.ahead;
                    let present = s.files.get_mut().present();
                    let more = native.slice(force).unwrap();
                    let s = &native.store;
                    let p = native.parts.as_ref().unwrap();
                    let action = if p.tails.is_some() {
                        1
                    } else if s.ahead != ahead {
                        5
                    } else if !s.requests.needed.is_empty() {
                        3
                    } else {
                        13
                    };
                    case("runworker", i);
                    i += 1;
                    println!(
                        "\tvar present: FixedArray[u32,{}]=fixed_new()",
                        present.len()
                    );
                    for (n, file) in present.iter().enumerate() {
                        println!("\tpresent[{n}]={file}");
                    }
                    println!("\treturn sw_test_worker(counted: {}, frozen: {frozen}, force: {force}, due: {due}, pressed: {pressed}, stage: {stage}, end: {end}, present: present.as_slice(), remain: {}, want: {action}, more: {more})",!many,s.requests.finished.len());
                }
            }
        }
    }
    let mut native = example();
    let data = [1, 31, 2, 0, 3, 33, 1, 29, 2, 20, 4, 0, 5, 50];
    for (rows, values) in [
        (&mut native.store.rows, &data[..6]),
        (&mut native.store.frozen, &data[6..]),
    ] {
        for pair in values.chunks(2) {
            rows.apply(&pair[..1], (pair[1] != 0).then_some(&pair[1..]));
        }
    }
    for (i, query) in [
        b"".as_slice(),
        &[1],
        &[3, 2, 1],
        &[4, 5, 6, 2, 2, 1, 1, 7, 3, 5],
    ]
    .into_iter()
    .enumerate()
    {
        let keys = query.chunks(1).collect::<Vec<_>>();
        let got = native.get_many(&keys).unwrap();
        for (k, v) in keys.iter().zip(&got) {
            assert_eq!(native.get(k).unwrap(), *v);
        }
        let answers = got
            .iter()
            .map(|v| v.as_ref().map_or(0, |v| v[0]))
            .collect::<Vec<_>>();
        case("runbatch", i);
        println!(
            "\treturn sw_test_requests(data: {}, ends: {}, keys: {}, runs: 0, want: {})",
            literal(&data),
            literal(&[0, 6, 14]),
            literal(query),
            literal(&answers)
        );
    }
}
