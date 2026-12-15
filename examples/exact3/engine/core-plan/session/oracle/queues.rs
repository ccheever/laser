use exact_plan::Value;

fn read_rows<'a>(trace: &str, op: u32, rows: impl Iterator<Item = (&'a str, &'a [Value])>) {
    let rows: Vec<_> = rows.collect();
    let count = rows.len() as u64;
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
        for (i, chunk) in data.chunks(8).enumerate() {
            let mut out = vec![count, data.len() as u64];
            out.extend_from_slice(chunk);
            record(trace, op, "", &[], &[index as u64, i as u64 * 8], 0, &out);
        }
    }
    record(trace, op, "", &[], &[count, 0], 0, &[count, 0]);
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
