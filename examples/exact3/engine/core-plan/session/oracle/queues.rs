use exact_plan::Value;

fn read_rows<'a>(trace: &str, op: u32, rows: impl Iterator<Item = (&'a str, &'a [Value])>) {
    let rows: Vec<_> = rows.collect();
    let count = rows.len() as u64;
    let mut packed = Vec::new();
    for (index, (name, args)) in rows.into_iter().enumerate() {
        let mut data = vec![(name.len() as u64) << 32 | args.len() as u64];
        for chunk in name.as_bytes().chunks(8) {
            let mut bytes = [0; 8];
            bytes[..chunk.len()].copy_from_slice(chunk);
            data.push(u64::from_le_bytes(bytes));
        }
        for value in args {
            let Value::Number(n) = value else { panic!() };
            data.push(n.to_bits());
        }
        if op == 10 {
            packed.extend_from_slice(&data);
        }
        for (i, chunk) in data.chunks(8).enumerate() {
            let mut out = vec![count, data.len() as u64];
            out.extend_from_slice(chunk);
            record(trace, op, "", &[], &[index as u64, i as u64 * 8], 0, &out);
        }
    }
    record(trace, op, "", &[], &[count, 0], 0, &[count, 0]);
    if op == 10 {
        let n = packed.len() as u64;
        for (i, page) in packed.chunks(9).enumerate() {
            let mut answer = vec![n];
            answer.extend_from_slice(page);
            record(trace, 50, "", &[], &[i as u64 * 9], 0, &answer);
        }
        record(trace, 50, "", &[], &[n], 0, &[n]);
    }
}

fn effects(trace: &str, s: &mut Session) {
    let long = "01234567🙂αβγ abcdefghijklmnopqrstuvwxyz\0ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    for (show, id) in [
        (true, "dialog"),
        (true, "12345678"),
        (true, "dialog"),
        (true, ""),
        (true, long),
        (false, "12345679"),
        (false, "12345678"),
        (false, "dialog"),
        (false, "dialog"),
        (false, ""),
    ] {
        if show {
            s.open_modal(id);
            record(trace, 6, id, &[], &[], 0, &[]);
        } else {
            let closed = s.close_modal(id);
            record(trace, 7, id, &[], &[], 0, &[closed as u64]);
        }
        read_rows(
            trace,
            8,
            s.open_modals()
                .unwrap_or_default()
                .iter()
                .map(|m| (m.as_str(), &[][..])),
        );
    }
    for line in ["", long, "水", "water", "水"] {
        s.push_log(line.to_owned());
        record(trace, 9, line, &[], &[], 0, &[]);
        assert_eq!(s.journal(), s.journal_lines());
        read_rows(trace, 10, s.journal().iter().map(|l| (l.as_str(), &[][..])));
    }
    for flags in 0..4 {
        let mut used = exact_core_plan::Counts::new();
        if flags & 1 != 0 {
            used.insert("stdlib.frame".into(), 0);
        }
        if flags & 2 != 0 {
            used.insert("stdlib.measure".into(), 1);
        }
        record(
            trace,
            15,
            "",
            &[],
            &[flags & 1, flags >> 1, 0],
            0,
            &[s.needs_geometry(&used) as u64],
        );
    }
    let commands = |rows: &[(String, Vec<Value>)]| {
        read_rows(
            trace,
            13,
            rows.iter().map(|(n, v)| (n.as_str(), v.as_slice())),
        );
    };
    for (name, values) in [
        ("reveal", vec![1., 2.]),
        ("close", vec![]),
        ("reveal", vec![3.]),
        ("reveal", vec![4., -0.]),
        ("reveal!", vec![5.]),
        ("", vec![]),
        (long, vec![7.; 13]),
        ("reveal", vec![6.]),
    ] {
        let args = values.iter().copied().map(Value::Number).collect();
        s.restore_commands(vec![(name.into(), args)]);
        let payload: Vec<_> = values.iter().map(|n| n.to_bits()).collect();
        record(trace, 11, name, &payload, &[], 0, &[]);
        commands(s.commands());
    }
    // Edits to the earlier queues must preserve commands and arguments.
    s.push_log("while queued".into());
    record(trace, 9, "while queued", &[], &[], 0, &[]);
    s.open_modal("dialog");
    record(trace, 6, "dialog", &[], &[], 0, &[]);
    let closed = s.close_modal(long);
    record(trace, 7, long, &[], &[], 0, &[closed as u64]);
    read_rows(
        trace,
        8,
        s.open_modals()
            .unwrap_or_default()
            .iter()
            .map(|m| (m.as_str(), &[][..])),
    );
    read_rows(trace, 10, s.journal().iter().map(|l| (l.as_str(), &[][..])));
    commands(s.commands());
    for (mode, key, arity) in [
        (2, "reveal", 1),
        (1, "missing", 0),
        (1, "reveal", 0),
        (2, long, 13),
        (0, "", 0),
        (0, "", 0),
    ] {
        let rows = match mode {
            0 => s.drain_commands(),
            1 => s.drain_matching_commands(|n| n == key),
            _ => s.drain_command_overloads(|n, a| n == key && a == arity),
        };
        record(
            trace,
            12,
            key,
            &[],
            &[mode, arity as u64],
            0,
            &[rows.len() as u64],
        );
        read_rows(
            trace,
            14,
            rows.iter().map(|(n, v)| (n.as_str(), v.as_slice())),
        );
        commands(s.commands());
        read_rows(
            trace,
            8,
            s.open_modals()
                .unwrap_or_default()
                .iter()
                .map(|m| (m.as_str(), &[][..])),
        );
        read_rows(trace, 10, s.journal().iter().map(|l| (l.as_str(), &[][..])));
    }
}

// once() keeps the first copy of a line within a single commit. Run
// against the public turn so credit refusal also exercises publication.
fn journal_turns(plan: &Plan) {
    let name = "journal";
    let mut s = launch(name, plan, 0., true).unwrap();
    s.open_modal("waiting");
    record(name, 6, "waiting", &[], &[], 0, &[]);
    s.restore_commands(vec![("run".into(), vec![Value::Number(3.)])]);
    record(name, 11, "run", &[3f64.to_bits()], &[], 0, &[]);
    for (refuse, lines) in [
        (false, vec![]),
        (false, vec!["", "", "a", "水", "a", "a\0", "", "水"]),
        (true, vec!["retry", "retry", "a"]),
        (false, vec!["retry", "retry", "a"]),
        (false, vec!["300f3c06c656", "2957ab39b58d", "300f3c06c656"]),
        (false, vec!["a", "b", "c", "d", "e", "f", "g", "h", "i"]),
        (false, vec!["a", "a"]),
        (false, vec![""]),
    ] {
        let cap = s.limits().outcome_records;
        if refuse {
            s.limits().outcome_records = s.core().outcomes().len();
        }
        let before = s.journal().len();
        let result = s.write_slots(Vec::new(), lines.iter().map(|s| s.to_string()).collect());
        s.limits().outcome_records = cap;
        let status = match result {
            Ok(_) if !refuse => 0,
            Err(ActionError::Core(exact_core::CoreVerdict::ResourceExhausted)) if refuse => 7,
            other => panic!("{other:?}"),
        };
        let mut text = String::new();
        let mut ends = Vec::new();
        for line in lines {
            text.push_str(line);
            ends.push(text.len() as u64);
        }
        let added = s.journal().len() - before;
        let lengths: Vec<_> = s.journal()[before..].iter().map(|s| s.len() as u64).collect();
        let width: u64 = lengths.iter().map(|n| 1 + n.div_ceil(8)).sum();
        record(name, 49, "", &lengths, &[], 0, &[width]);
        record(
            name,
            26,
            &text,
            &ends,
            &[u64::from(!refuse)],
            status,
            &[added as u64],
        );
        read_rows(name, 10, s.journal().iter().map(|l| (l.as_str(), &[][..])));
        read_rows(
            name,
            8,
            s.open_modals()
                .unwrap()
                .iter()
                .map(|l| (l.as_str(), &[][..])),
        );
        read_rows(
            name,
            13,
            s.commands().iter().map(|(n, v)| (n.as_str(), v.as_slice())),
        );
    }
}

fn callback_drains(plan: &Plan) {
    let trace = "callback";
    let mut s = launch(trace, plan, 0., true).unwrap();
    s.push_log("kept".into());
    record(trace, 9, "kept", &[], &[], 0, &[]);
    s.open_modal("also kept");
    record(trace, 6, "also kept", &[], &[], 0, &[]);
    for (name, nums) in [
        ("open", vec![4., 5.]),
        ("close", vec![]),
        ("open", vec![1.]),
        ("open", vec![2.]),
        ("close", vec![3.]),
        ("", vec![]),
        ("longer🙂", vec![6.; 10]),
    ] {
        let args = nums.iter().copied().map(Value::Number).collect();
        s.restore_commands(vec![(name.into(), args)]);
        let payload = nums.iter().map(|n| n.to_bits()).collect::<Vec<_>>();
        record(trace, 11, name, &payload, &[], 0, &[]);
    }
    for pass in 0..5 {
        let mut answers = Vec::new();
        let before: Vec<_> = s
            .commands()
            .iter()
            .map(|(n, v)| (n.clone(), v.len()))
            .collect();
        let selected = s.drain_command_overloads(|name, arity| {
            assert_eq!(before[answers.len()], (name.to_owned(), arity));
            let take = match pass {
                0 => false,
                1 => answers.len() % 3 == 0,
                2 => name == "open" && arity == 1,
                _ => true,
            };
            answers.push(take as u64);
            take
        });
        assert_eq!(answers.len(), before.len());
        record(trace, 29, "", &answers, &[], 0, &[selected.len() as u64]);
        read_rows(
            trace,
            14,
            selected.iter().map(|(n, v)| (n.as_str(), v.as_slice())),
        );
        read_rows(
            trace,
            13,
            s.commands().iter().map(|(n, v)| (n.as_str(), v.as_slice())),
        );
        read_rows(
            trace,
            8,
            s.open_modals()
                .unwrap()
                .iter()
                .map(|l| (l.as_str(), &[][..])),
        );
        read_rows(trace, 10, s.journal().iter().map(|l| (l.as_str(), &[][..])));
    }
}

fn command_batches() {
    let source = "component App\n  state a = true\n  action dismiss\n    close()\n  view\n    text \"commands\"\n";
    let p = contract::compile(source).unwrap();
    let trace = "command_batches";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let inspect = |s: &Session| {
        read_rows(trace, 13, s.commands().iter().map(|(n, v)| (n.as_str(), v.as_slice())));
    };
    for rows in [
        vec![("run", 1.), ("run!", 2.), ("", 3.)],
        vec![("run", 4.), ("水", 5.), ("run", 6.)],
        vec![],
    ] {
        let mut names = String::new();
        let mut batch = Vec::new();
        let mut prior = Vec::new();
        for (name, value) in rows {
            names.push_str(name);
            batch.push((name.len() as u64) << 32 | 1);
            let number = Value::Number(value);
            batch.push(value.to_bits());
            prior.push((name.to_owned(), vec![number]));
        }
        s.restore_commands(prior);
        record(trace, 47, &names, &batch, &[0], 0, &[]);
        inspect(&s);
    }
    s.action(ActionsId(0), &[]).unwrap();
    record(trace, 47, "close", &[5 << 32], &[1], 0, &[]);
    inspect(&s);
    for (mode, key) in [(1, "ru"), (1, "run"), (2, ""), (1, ""), (0, ""), (0, "")] {
        let prior = s.commands().to_vec();
        let mut answers = vec![];
        let picked = match mode {
            0 => s.drain_commands(),
            1 => s.drain_named_commands(key).into_iter().map(|v| (key.to_owned(), v)).collect(),
            _ => s.drain_command_overloads(|name, _| {
                let yes = name == "水" || name == "close";
                answers.push(yes as u64);
                yes
            }),
        };
        let mut order = vec![picked.len() as u64];
        for row in picked.iter().chain(s.commands()) {
            let at = prior.iter().position(|v| v == row).unwrap();
            assert!(!order[1..].contains(&(at as u64)));
            order.push(at as u64);
        }
        record(trace, 48, key, &answers, &[mode], 0, &order);
        read_rows(trace, 14, picked.iter().map(|(n, v)| (n.as_str(), v.as_slice())));
        inspect(&s);
    }
}

fn command_payloads() {
    fn packed(dst:&mut Vec<u64>, bytes:&[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word=[0u8;8];
            word[..chunk.len()].copy_from_slice(chunk);
            dst.push(u64::from_le_bytes(word));
        }
    }
    let trace="command_payloads";
    let p=contract::compile("component App\n  state a = true\n  view\n    text \"commands\"\n").unwrap();
    let mut s=launch(trace,&p,0.,true).unwrap();
    let mut loans=0;
    for (name,args) in [
        ("ok",vec![]),
        ("",vec![Value::Number(-0.)]),
        ("水",vec![Value::str("字\0after")]),
        ("note",vec![Value::some(Value::record(vec![Value::Bool(true),Value::NONE]))]),
        ("oops",vec![Value::Number(f64::INFINITY)]),
        ("many",vec![Value::list(vec![Value::Number(12.);12])]),
    ] {
        let wire=Value::list(args.clone()).to_bytes();
        let header=((name.len() as u64)<<32)|args.len() as u64;
        let mut data=name.as_bytes().to_vec();
        data.extend(&wire);
        let loan=if Value::from_bytes(&wire).is_ok() {0} else {loans+=1;loans};
        s.restore_commands(vec![(name.to_owned(),args)]);
        record_bytes(trace,120,&data,&[header,wire.len() as u64],&[0],0,&[loans,loan]);
        let mut expected=vec![0,1,header];
        packed(&mut expected,name.as_bytes());
        expected[0]=expected.len() as u64;
        record(trace,121,"",&[],&[2],0,&expected);
        assert_eq!(s.commands().len(),1);
        assert_eq!(s.commands()[0].0,name);
        assert_eq!(Value::list(s.commands()[0].1.clone()).to_bytes(),wire);
        expected.extend([loan,if loan==0 {wire.len() as u64} else {0}]);
        if loan==0 {packed(&mut expected,&wire);}
        expected[0]=expected.len() as u64;
        if expected.len()>10 {expected.truncate(2);}
        record(trace,121,"",&[],&[0],0,&expected);
        let received=s.drain_commands();
        assert_eq!(received.len(),1);
        assert_eq!(received[0].0,name);
        assert_eq!(Value::list(received[0].1.clone()).to_bytes(),wire);
        record(trace,48,"",&[],&[0],0,&[1,0]);
        record(trace,121,"",&[],&[1],0,&expected);
        record(trace,122,"",&[],&[],0,&[]);
        assert!(s.commands().is_empty());
        record(trace,121,"",&[],&[0],0,&[2,0]);
    }
    for (i,bits) in [0x7ff8_1111_cafe_1212,0xfff0_0000_0000_0000,0x8000_0000_0000_0000].into_iter().enumerate() {
        for depth in [0,1,62,64,65,136] {
            let mut item=Value::Number(f64::from_bits(bits));
            for _ in 0..depth {item=Value::some(item);}
            let args=vec![Value::str("modal 🪴"),item,Value::list(vec![Value::Unit,Value::NONE])];
            let wire=Value::list(args.clone()).to_bytes();
            let name="showModal";
            s.restore_commands(vec![(name.to_owned(),args)]);
            assert_eq!(s.commands().len(),1);
            assert_eq!(Value::list(s.commands()[0].1.clone()).to_bytes(),wire);
            let received=s.drain_commands();
            assert_eq!(received.len(),1);
            assert_eq!(received[0].0,name);
            let actual=Value::list(received[0].1.clone()).to_bytes();
            assert_eq!(wire,actual);
            assert!(s.commands().is_empty());
            let mut data=name.as_bytes().to_vec();
            data.extend(&wire);
            let header=((name.len() as u64)<<32)|received[0].1.len() as u64;
            let sum=actual.iter().enumerate().map(|(i,b)|((i+1) as u64)*u64::from(*b)).sum::<u64>();
            record_bytes(&format!("cmdpool_step_{i}_{depth}"),230,&data,&[header,wire.len() as u64],&[],0,
                &[received.len() as u64,actual.len() as u64,sum]);
        }
    }
}

fn modal_batches() {
    let source=r#"component App:
  state title = "initial"
  action open(input: string):
    showModal(input)
  action hide(input: string):
    close(input)
  action pair:
    showModal("a")
    showModal("b")
  action clear:
    close("b")
    close("a")
  view:
    text title
"#;
    let p=contract::compile(source).unwrap();
    let trace="modal_batches";
    let mut s=launch(trace,&p,0.,true).unwrap();
    let inspect=|s:&Session| {
        read_rows(trace,8,s.open_modals().unwrap().iter().map(|name|(name.as_str(),&[][..])));
    };
    for (action,id) in [(2,""),(0,"a"),(0,"café🙂"),(1,"a"),(0,""),(0,"字\0ok"),(1,""),(3,""),(1,"absent"),(2,""),(3,"")] {
        let n=s.commands().len();
        let args=if action<2 {vec![Value::str(id)]} else {Vec::new()};
        s.action(ActionsId(action),&args).unwrap();
        let mut bytes=Vec::new();
        let mut sizes=Vec::new();
        for (cmd,params) in &s.commands()[n..] {
            let wire=Value::list(params.clone()).to_bytes();
            bytes.extend(cmd.as_bytes());
            bytes.extend(&wire);
            sizes.extend([((cmd.len() as u64)<<32)|params.len() as u64,wire.len() as u64]);
        }
        assert_eq!(sizes.len(),if action<2 {2} else {4});
        record_bytes(trace,120,&bytes,&sizes,&[1],0,&vec![0;sizes.len()/2+1]);
        inspect(&s);
    }
    // Restoring an undelivered command must not reopen a dialog.
    let wire=Value::list(vec![Value::str("a")]).to_bytes();
    let mut data=b"showModal".to_vec();
    data.extend(&wire);
    s.restore_commands(vec![("showModal".into(),vec![Value::str("a")])]);
    record_bytes(trace,120,&data,&[9<<32|1,wire.len() as u64],&[0],0,&[0,0]);
    inspect(&s);
    assert!(!s.open_modals().unwrap().iter().any(|id|id=="a"));
}
