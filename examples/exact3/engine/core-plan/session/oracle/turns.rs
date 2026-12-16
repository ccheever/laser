mod bound_map;
use exact_plan::{ActionsId, SlotsId};

fn modal_bounds(trace: &str, p: &Plan) {
    if trace=="bounds" { bound_map::cases(); }
    let mut s = launch(trace, p, 0., true).unwrap();
    for (group, dimensions, refuse) in [
        (0, Some((0., 1.)), false),
        (1, None, false),
        (2, Some((0., 1.)), false),
        (2, Some((-1., 1.)), false),
        (1, Some((f32::NAN, 1.)), false),
        (1, Some((1., f32::INFINITY)), false),
        (1, Some((1., 33554432.)), false),
        (2, Some((1., 0.0078124)), false),
        (2, Some((1., 0.0078125)), false),
        (2, Some((1., 0.015625)), false),
        (1, Some((22., 12.)), false),
        (1, Some((22.001, 12.)), false),
        (1, Some((22.5, 12.)), true),
        (1, Some((22.5, 12.)), false),
        (1, Some((22.5, 12.)), false),
        (2, None, true),
        (2, None, false),
        (2, None, false),
        (1, None, false),
    ] {
        let cap = s.limits().outcome_records;
        if refuse {
            s.limits().outcome_records = s.core().outcomes().len();
        }
        let answer = s.set_modal_container_bounds(group, dimensions);
        s.limits().outcome_records = cap;
        let (status, changed) = match answer {
            Ok(b) => (0, b),
            Err(exact_core::CoreVerdict::Refused(exact_core::RefusalCause::Fault(
                exact_core::CoreFault::InvalidPlan,
            ))) => (5, false),
            Err(exact_core::CoreVerdict::ResourceExhausted) if refuse => (7, false),
            Err(e) => panic!("{e:?}"),
        };
        let (w, h) = dimensions.unwrap_or_default();
        record(
            trace,
            18,
            "",
            &[],
            &[
                group as u64,
                p.router.is_some() as u64,
                dimensions.is_some() as u64,
                w.to_bits() as u64,
                h.to_bits() as u64,
                u64::from(!refuse),
            ],
            status,
            &[changed as u64],
        );
    }
}

fn slots(trace: &str, s: &Session, n: usize) {
    for id in 0..n {
        let slot = SlotsId(id as u32);
        let v = s.slot(slot).unwrap().as_number().unwrap();
        let pc = s.last_write_pc(slot).unwrap_or(u64::MAX);
        record(trace, 23, "", &[], &[id as u64], 0, &[v.to_bits(), pc]);
    }
}

fn scalar_turns() {
    let p = contract::compile("component App\n  state a = 1\n  state b = 2\n  action set(v: number)\n    b = a\n    a = v\n  action reset\n    a = 3\n    b = 4\n  view\n    text \"ok\"\n").unwrap();
    let trace = "scalar";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let initial = [1f64.to_bits(), 2f64.to_bits()];
    record(trace, 20, "", &initial, &[], 0, &[]);
    slots(trace, &s, initial.len());
    for (direct, refuse, rows) in [
        (true, false, vec![(0, 5.), (0, 6.), (1, 9.)]),
        (false, false, vec![(0, 0.), (1, f64::NAN)]),
        (false, true, vec![(0, 4.)]),
        (false, false, vec![(0, 3.), (0, 7.)]),
        (false, false, vec![(1, 0.), (0, -0.)]),
        (false, false, vec![(1, -0.), (0, 0.)]),
        (true, false, vec![(0, 12.)]),
    ] {
        let args: Vec<_> = rows
            .iter()
            .flat_map(|&(i, v)| [i as u64, v.to_bits()])
            .collect();
        let writes: Vec<_> = rows
            .iter()
            .map(|&(i, v)| (SlotsId(i), Value::Number(v)))
            .collect();
        if direct {
            s.set_slots_direct(&writes);
            record(trace, 21, "", &args, &[], 0, &[]);
        } else {
            let cap = s.limits().outcome_records;
            if refuse {
                s.limits().outcome_records = s.core().outcomes().len();
            }
            let result = s.write_slots(writes, Vec::new());
            s.limits().outcome_records = cap;
            let (status, result) = match result {
                Ok(written) => (
                    0,
                    std::iter::once(written.len() as u64)
                        .chain(written.iter().map(|x| x.0 as u64))
                        .collect::<Vec<_>>(),
                ),
                Err(ActionError::NonFiniteValue { name }) => {
                    (10, vec![if name == "a" { 0 } else { 1 }])
                }
                Err(ActionError::Core(exact_core::CoreVerdict::ResourceExhausted)) if refuse => {
                    (7, vec![])
                }
                Err(e) => panic!("{e:?}"),
            };
            record(trace, 22, "", &args, &[u64::from(!refuse)], status, &result);
        }
        slots(trace, &s, initial.len());
    }
    for (id, values) in [
        (2, vec![]),
        (0, vec![]),
        (0, vec![1., 2.]),
        (1, vec![1.]),
        (0, vec![f64::INFINITY]),
        (0, vec![15.]),
        (0, vec![17.]),
        (1, vec![]),
    ] {
        invoke_numbers(trace, &p, &mut s, id, &values);
    }
    s.clear_last_write_pcs();
    record(trace, 41, "", &[], &[], 0, &[]);
    slots(trace, &s, initial.len());
}

fn invoke_numbers(trace: &str, p: &Plan, s: &mut Session, id: u32, values: &[f64]) {
    let params: Vec<_> = values.iter().copied().map(Value::Number).collect();
    let mut args: Vec<_> = values.iter().map(|v| v.to_bits()).collect();
    let mut code = &[][..];
    let mut expected = 0;
    if let Some(row) = p.actions.get(id as usize) {
        expected = row.params.len;
        code = p.code(row.body);
        args.extend(row.writes.iter().map(|i| p.write(i).slot.0 as u64));
    }
    let (status, out) = match s.action(ActionsId(id), &params) {
        Ok(()) => (0, vec![]),
        Err(ActionError::UnknownAction(i)) => (9, vec![i.0 as u64]),
        Err(ActionError::Arity {
            expected, actual, ..
        }) => (11, vec![expected as u64, actual as u64]),
        Err(ActionError::NonFiniteValue { name }) => {
            let index = if name == "b" || name == "y" { 1 } else { 0 };
            (10, vec![index])
        }
        Err(e) => panic!("{e:?}"),
    };
    let bytes = code.iter().map(|b| format!("{b:02x}")).collect::<String>();
    println!(
        "{trace}\t24\t{bytes}\t{}\t{id},{},{expected},{}\t{status}\t{}",
        words(&args),
        p.actions.len(),
        params.len(),
        words(&out)
    );
    slots(trace, s, 2);
}

fn arithmetic_turns() {
    let p = contract::compile(
        r#"component App
  state a = 7
  state b = 2
  action fold(x: number, y: number)
    let old = a
    a = (a + x) * (b - y)
    b = old % b
  action choose(x: number)
    let old = a
    a = x > 0 ? -x : b
    b = old == x ? 12 : old / 2
  action divide(x: number)
    a = x
    b = b / x
  action reset
    a = 7
    b = 2
  view
    text "ok"
"#,
    )
    .unwrap();
    let trace = "arithmetic";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let initial = [7f64.to_bits(), 2f64.to_bits()];
    record(trace, 20, "", &initial, &[], 0, &[]);
    slots(trace, &s, initial.len());
    for (id, values) in [
        (0, vec![1., 4.]),
        (1, vec![3.]),
        (1, vec![-3.]),
        (2, vec![0.]),
        (2, vec![4.]),
        (0, vec![1., f64::NAN]),
        (0, vec![f64::MAX, 7.]),
        (3, vec![]),
        (1, vec![7.]),
        (2, vec![-0.]),
        (3, vec![]),
    ] {
        invoke_numbers(trace, &p, &mut s, id, &values);
    }
}

fn division_turns() {
    let source = include_str!(concat!(env!("CP_FIXTURES"), "/division.contract"));
    let p = Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
    let trace = "division";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let initial = [7.0f64.to_bits(), 2.0f64.to_bits()];
    record(trace, 20, "", &initial, &[], 0, &[]);
    let derive = exact_plan::DerivesId(0);
    let formula = p.code(p.derive(derive).body);
    for id in [0, 1, 0, 1] {
        let row = &p.actions[id as usize];
        let body = p.code(row.body);
        let code = body
            .iter()
            .chain(formula)
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let slots_written = row
            .writes
            .iter()
            .map(|i| p.write(i).slot.0 as u64)
            .collect::<Vec<_>>();
        let (status, answer) = match s.action(ActionsId(id), &[]) {
            Ok(()) => (0, s.derive(derive).unwrap().as_number().unwrap().to_bits()),
            Err(ActionError::NonFiniteDerive { name }) => {
                assert_eq!(name, p.str(p.derive(derive).name));
                (14, u64::from(derive.0))
            }
            Err(e) => panic!("{e:?}"),
        };
        println!(
            "{trace}\t25\t{code}\t{}\t{id},{},0,0,{},{}\t{status}\t{answer}",
            words(&slots_written),
            p.actions.len(),
            body.len(),
            derive.0
        );
        slots(trace, &s, initial.len());
    }
}

fn geometry_turns() {
    let source = r#"component App
  state left = 0
  state top = 0
  state wide = 0
  state high = 0
  state provisional = false
  state unavailable = false
  action snapshot(id: string)
    let box = frame(id)
    left = box.x
    top = box.y
    wide = box.width
    high = box.height
    provisional = box.provisional
    unavailable = box.unavailable
  action measureBox
    let box = measure("box")
    left = box.x
    top = box.y
    wide = box.width
    high = box.height
    provisional = box.provisional
    unavailable = box.unavailable
  view
    view id="box" width=30 height=42
"#;
    let plan = contract::compile(source).unwrap();
    let trace = "geometry";
    let mut s = launch(trace, &plan, 0., true).unwrap();
    s.push_log("before".into());
    record(trace, 9, "before", &[], &[], 0, &[]);
    s.open_modal("dialog");
    record(trace, 6, "dialog", &[], &[], 0, &[]);
    s.restore_commands(vec![("run".into(), vec![Value::Number(12.)])]);
    record(trace, 11, "run", &[12f64.to_bits()], &[], 0, &[]);
    for entries in [
        vec![],
        vec![
            ("box", [-1.25, 2.5, 3.75, 4.]),
            ("", [7., 8., 9., 10.]),
            ("boxx", [11., 12., 13., 14.]),
            ("longer🙂", [0.125, 1., 123.5, 99.]),
            ("水", [33., -3., 6., 0.]),
        ],
        vec![("box", [1., 2., 3., 4.])],
        vec![("abc", [5., 6., 7., 8.])],
        vec![],
    ] {
        let map: std::collections::BTreeMap<String, [f64; 4]> =
            entries.into_iter().map(|(k, v)| (k.into(), v)).collect();
        let mut keys = String::new();
        let mut args = Vec::new();
        for (k, frame) in &map {
            keys.push_str(k);
            args.push(keys.len() as u64);
            args.extend(frame.map(f64::to_bits));
        }
        s.set_geometry_frames(map);
        record(trace, 27, &keys, &args, &[], 0, &[]);
        for key in [
            "box",
            "boxx",
            "bo",
            "",
            "水",
            "longer🙂",
            "abc",
            "absent",
            "box",
        ] {
            s.action(ActionsId(0), &[Value::str(key)]).unwrap();
            geometry_reply(trace, &s, key, 0);
        }
        s.action(ActionsId(1), &[]).unwrap();
        geometry_reply(trace, &s, "box", 1);
        read_rows(trace, 10, s.journal().iter().map(|l| (l.as_str(), &[][..])));
        read_rows(
            trace,
            8,
            s.open_modals()
                .unwrap()
                .iter()
                .map(|l| (l.as_str(), &[][..])),
        );
        read_rows(
            trace,
            13,
            s.commands().iter().map(|(n, v)| (n.as_str(), v.as_slice())),
        );
    }
}

fn geometry_reply(trace: &str, s: &Session, key: &str, op: u64) {
    let mut result = Vec::new();
    for field in ["left", "top", "wide", "high"] {
        result.push(
            s.slot_by_name(field)
                .unwrap()
                .as_number()
                .unwrap()
                .to_bits(),
        );
    }
    for field in ["provisional", "unavailable"] {
        result.push(s.slot_by_name(field).unwrap().as_bool().unwrap() as u64);
    }
    record(trace, 28, key, &[], &[op, 1], 0, &result);
}

fn direct_turns() {
    let p = contract::compile("component App\n  state a = 1\n  state b = true\n  state c = 2\n  view\n    text \"direct\"\n").unwrap();
    let trace = "direct";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let token = |value: &Value| match value {
        Value::Bool(v) => u64::MAX - u64::from(*v),
        Value::Number(v) => v.to_bits(),
        _ => unreachable!(),
    };
    let read = |s: &Session, graph: &[Value]| {
        for (i, fallback) in graph.iter().enumerate() {
            let value = token(s.slot(SlotsId(i as u32)).unwrap());
            let prior = token(fallback);
            // Every pending value here is distinct from its committed value.
            record(
                trace,
                31,
                "",
                &[],
                &[i as u64, prior],
                0,
                &[u64::from(value != prior), value],
            );
        }
    };
    let graph = [Value::Number(1.), Value::Bool(true), Value::Number(2.)];
    read(&s, &graph);
    for batch in [
        vec![
            (SlotsId(2), Value::Number(-0.)),
            (SlotsId(1), Value::Bool(false)),
        ],
        vec![
            (SlotsId(0), Value::Number(8.)),
            (SlotsId(2), Value::Number(4.)),
            (SlotsId(0), Value::Number(9.)),
        ],
    ] {
        s.set_slots_direct(&batch);
        for (id, value) in batch {
            record(trace, 30, "", &[], &[id.0 as u64, token(&value)], 0, &[]);
        }
        read(&s, &graph);
    }
    let cap = s.limits().outcome_records;
    s.limits().outcome_records = s.core().outcomes().len();
    assert!(matches!(
        s.write_slots(Vec::new(), Vec::new()),
        Err(ActionError::Core(
            exact_core::CoreVerdict::ResourceExhausted
        ))
    ));
    s.limits().outcome_records = cap;
    read(&s, &graph);
    // Overwrite all pending values so a stale direct fact is observable.
    let next = [Value::Number(3.), Value::Bool(true), Value::Number(6.)];
    let writes = next
        .iter()
        .enumerate()
        .map(|(i, v)| (SlotsId(i as u32), v.clone()))
        .collect();
    s.write_slots(writes, Vec::new()).unwrap();
    record(trace, 32, "", &[], &[], 0, &[]);
    read(&s, &next);
}

fn named_root_turns() {
    let source = include_str!(concat!(env!("CP_FIXTURES"), "/division.contract"));
    let p = Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
    let trace = "root_names";
    let s = launch(trace, &p, 0., true).unwrap();
    for query in ["a", "b", "q", "aa", "", "Q", "é", "a\0"] {
        for derives in [false, true] {
            let mut text = String::from(query);
            let mut ends = Vec::new();
            let mut add = |name: &str, owned: bool| {
                text.push_str(name);
                ends.push(text.len() as u64 | (u64::from(owned) << 32));
            };
            let answer = if derives {
                for row in p.derives.iter() {
                    add(p.str(row.name), row.owner.is_some());
                }
                s.derive_by_name(query).map(|value| {
                    (0..p.derives.len())
                        .find(|&i| {
                            s.derive(exact_plan::DerivesId(i as u32))
                                .is_some_and(|v| std::ptr::eq(v, value))
                        })
                        .unwrap()
                })
            } else {
                for row in p.slots.iter() {
                    add(p.str(row.name), row.owner.is_some());
                }
                s.slot_by_name(query).map(|value| {
                    (0..p.slots.len())
                        .find(|&i| {
                            s.slot(SlotsId(i as u32))
                                .is_some_and(|v| std::ptr::eq(v, value))
                        })
                        .unwrap()
                })
            };
            record(
                trace,
                33,
                &text,
                &ends,
                &[query.len() as u64],
                0,
                &[answer.map_or(u32::MAX as u64, |i| i as u64)],
            );
        }
    }
}

fn timer_views() {
    for active in [false, true] {
        let source = r#"component App
  state ticks = 0
  state active = ENABLE
  action tick
    ticks = ticks + 1
  task pulse mount
    every(100, tick)
  task delayed mount
    after(30, tick)
  task gated when active
    every(250, tick)
  task slow mount
    every(500, tick)
  task redraw mount
    every(frame, tick)
  task repeat mount
    every(100, tick)
  view
    text `${ticks.toString()}`
"#
        .replace("ENABLE", if active { "true" } else { "false" });
        let p = Plan::decode(&contract::compile(&source).unwrap().encode()).unwrap();
        let trace = if active { "timer_on" } else { "timer_off" };
        let mut s = launch(trace, &p, 1024.5, true).unwrap();
        let facts: Vec<_> = p
            .timers
            .iter()
            .map(|row| {
                assert!(!row.keyed);
                u64::from(row.frame)
                    | u64::from(row.once) << 1
                    | u64::from(row.change) << 2
                    | u64::from(row.gated) << 3
                    | u64::from(active && row.gated) << 8
                    | (row.interval_ms as u64) << 32
            })
            .collect();
        let armed = s.armed_timers();
        assert_eq!(armed.len(), 5 + usize::from(active));
        for skip in [0, 4, armed.len(), armed.len() + 1] {
            let mut answer = vec![armed.len() as u64];
            for &(i, deadline) in armed.iter().skip(skip).take(4) {
                answer.extend([i as u64, deadline.to_bits()]);
            }
            record(trace, 34, "", &facts, &[skip as u64], 0, &answer);
        }
        canonical_tail(trace, &p, &mut s, &armed);
    }
}

fn inherited_timers() {
    let source = r#"component App:
  state enabled = false
  state seen = 0
  action follow:
    seen = seen + 1
  task follow when enabled key=0:
    change(follow)
  view:
    text `${seen}`
"#;
    let p = Plan::decode(&contract::compile(source).unwrap().encode()).unwrap();
    let trace = "change_key";
    let mut s = launch(trace, &p, 414.5, true).unwrap();
    let row = &p.timers[0];
    assert!(row.change && row.gated && row.keyed && row.interval_ms == 0);
    let flags = (u64::from(row.once) << 1) | 4 | 8 | 16;
    for key in [
        Some(19.25),
        Some(-0.),
        None,
        Some(580.),
        Some(f64::INFINITY),
        None,
    ] {
        s.set_change_key(key);
        record(
            trace,
            36,
            "",
            &[],
            &[u64::from(key.is_some()), key.unwrap_or_default().to_bits()],
            0,
            &[],
        );
        for on in [true, false] {
            s.write_slots(vec![(SlotsId(0), Value::Bool(on))], Vec::new())
                .unwrap();
            let timers = s.armed_timers();
            let mut answer = vec![timers.len() as u64];
            for (i, deadline) in timers {
                answer.extend([i as u64, deadline.to_bits()]);
            }
            record(
                trace,
                38,
                "",
                &[flags | u64::from(on) << 8, 0],
                &[],
                0,
                &answer,
            );
        }
    }
}

fn write_sites() {
    // All the actions are straight-line. Read the store inputs directly
    // from their bytecode, then ask the session which PC it retained.
    let p = contract::compile(
        r#"component App
  state first = 0
  state second = true
  state last = 1
  action both
    first = 1
    second = false
    first = 2
  action third
    last = 8
  view
    text "writes"
"#,
    )
    .unwrap();
    let trace = "write_sites";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let read = |s: &Session| {
        for slot in [2, 1, 0, u32::MAX] {
            let answer = match s.last_write_pc(SlotsId(slot)) {
                Some(pc) => vec![1, pc],
                None => vec![0],
            };
            record(trace, 40, "", &[], &[u64::from(slot)], 0, &answer);
        }
    };
    read(&s);
    for id in [0, 1, 0] {
        s.action(ActionsId(id), &[]).unwrap();
        record(trace, 113, "", &[], &[id.into()], 0, &[]);
        let mut r = exact_plan::bytes::Reader::new(p.code(p.actions[id as usize].body));
        while !r.is_empty() {
            let at = r.position();
            let (op, args) = exact_core_eval::instruction(&mut r).unwrap();
            if op == exact_plan::Opcode::StoreSlot {
                let packed=(u64::from(id)<<32)|at as u64;
                record(trace, 114, "", &[], &[args[0], at as u64], 0, &[1,packed]);
            }
        }
        record(trace, 115, "", &[], &[], 0, &[]);
        record(trace, 114, "", &[], &[0, 0], 0, &[0]);
        read(&s);
        assert!(s.action(ActionsId(u32::MAX), &[]).is_err());
        read(&s);
    }
    s.clear_last_write_pcs();
    record(trace, 41, "", &[], &[], 0, &[]);
    read(&s);
}

fn committed_effects() {
    let source = r#"routes nav
  tab home "/"
  tab other "/other"

component App
  action replace
    nav = reset(nav, path("home"))
  action show
    showModal("confirm")
  action missing
    showModal("absent")
  action hide
    close("confirm")
  view
    column
      text "home"
      dialog id="confirm" role="alertdialog"
        text "confirm"
        button commandfor="confirm" command="close"
          text "Close"
"#;
    let p = contract::compile(source).unwrap();
    let trace = "committed_effects";
    let mut s = launch(trace, &p, 0., true).unwrap();
    // A companion observes every accepted commit. Keep the primary
    // session unread across refusal and replacement.
    let mut observer = exact_core_plan::boot_selected(
        &p,
        1,
        Default::default(),
        "/",
        0.,
        exact_core_link::dynamic(StyleColumn::Web),
    )
    .unwrap();
    let route = |s: &Session| {
        let (routes, v) = s.route().unwrap();
        routes.router(v).unwrap()
    };
    let take = |s: &mut Session| {
        let answer = s.take_did_reset();
        record(trace, 46, "", &[], &[], 0, &[answer as u64]);
        answer
    };
    assert!(!take(&mut s));
    for (enabled, action, read) in [
        (false, 2, true),
        (true, 0, false),
        (true, 2, true),
        (true, 1, true),
        (true, 3, true),
        (false, 0, true),
        (true, 0, false),
        (false, 2, true),
    ] {
        s.set_validate_dialog_commands(enabled);
        record(trace, 42, "", &[], &[enabled as u64], 0, &[]);
        let old = route(&s);
        let result = s.action(ActionsId(action), &[]);
        let accepted = match result {
            Ok(()) => true,
            Err(ActionError::Core(exact_core::CoreVerdict::Refused(
                exact_core::RefusalCause::Fault(exact_core::CoreFault::InvalidPlan),
            ))) => false,
            other => panic!("unexpected action {action} {other:?}"),
        };
        observer.set_validate_dialog_commands(enabled);
        assert_eq!(observer.action(ActionsId(action), &[]).is_ok(), accepted);
        let reset = observer.take_did_reset();
        assert_eq!(reset, action == 0);
        if reset {
            assert!(accepted);
            let new = route(&s);
            let visits: Vec<_> = new
                .tabs
                .iter()
                .flat_map(|t| t.stack.iter().map(|e| e.id))
                .collect();
            record(
                trace,
                44,
                "",
                &visits,
                &[0, old.next, new.next],
                0,
                &[reset as u64],
            );
        } else {
            let cmd = if action == 3 { "close" } else { "showModal" };
            let target = if action == 2 { 1 } else { 2 };
            record(
                trace,
                43,
                cmd,
                &[],
                &[1, target],
                if accepted { 0 } else { 17 },
                &[0],
            );
        }
        if accepted {
            record(trace, 45, "", &[], &[reset as u64], 0, &[]);
        }
        if read {
            take(&mut s);
            assert!(!take(&mut s));
        }
    }
}

// The eight-reader, non-HTTP case from data_work_tests. Observe public
// borrowed values around success, a zero answer and a failed request.
fn resource_views() {
    let n = 8;
    let mut source = String::from("component App\n");
    for i in 0..n {
        source.push_str(&format!(
            "  resource answer{i} = read{i}() as shape number\n"
        ));
    }
    source.push_str("  view\n    column\n");
    for i in 0..n {
        source.push_str(&format!("      text answer{i}.toString()\n"));
    }
    let p = contract::compile(&source).unwrap();
    let trace = "resources";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let first = s.take_revision().unwrap();
    s.acknowledge(first.epoch).unwrap();
    let calls = s.take_calls();
    assert_eq!(calls.len(), n);
    for step in 0..4 {
        if step != 0 {
            let value = [Some(Value::Number(7.)), Some(Value::Number(0.)), None][step - 1].clone();
            s.settle_work(calls[step - 1].capability, value).unwrap();
            if let Some(revision) = s.take_revision() {
                s.acknowledge(revision.epoch).unwrap();
            }
        }
        canonical_many(trace,&s,&p);
        for query in [
            "answer0", "answer1", "answer2", "answer7", "answer", "answer00", "é", "",
        ] {
            let mut text = String::from(query);
            let mut ends = Vec::new();
            for row in p.resources.iter() {
                text.push_str(p.str(row.name));
                ends.push(text.len() as u64);
            }
            let value = s.resource_by_name(query);
            let asked = s.resource_asked_by_name(query);
            let snapshot = s.resource_snapshot(query);
            let settled = s.resource_settled_value(query);
            let index = value.map(|v| {
                (0..n)
                    .find(|&i| s.resource_value(i).is_some_and(|x| std::ptr::eq(v, x)))
                    .unwrap()
            });
            assert_eq!(asked, index.and_then(|i| s.resource_asked(i)));
            assert_eq!(snapshot.is_some(), value.is_some());
            for _ in 0..4 {
                record(
                    trace,
                    33,
                    &text,
                    &ends,
                    &[query.len() as u64],
                    0,
                    &[index.map_or(u32::MAX as u64, |i| i as u64)],
                );
            }
            if let Some((pending, failed, _, current, _)) = snapshot {
                assert_eq!(value, Some(&current));
                record(
                    trace,
                    52,
                    "",
                    &[],
                    &[u64::from(step == 3 && index == Some(2)), 1, 0, 0, 1],
                    0,
                    &[failed as u64],
                );
                if settled.is_some() {
                    assert_eq!(settled, value);
                }
                let decision = settled.is_some() as u64;
                let query = [pending as u64, failed as u64];
                if pending && !failed {
                    record(trace, 51, "", &[], &query, 0, &[2]);
                    record(
                        trace,
                        51,
                        "",
                        &[],
                        &[1, 0, 1, current.as_number().unwrap().to_bits(), 0],
                        0,
                        &[decision],
                    );
                } else {
                    record(trace, 51, "", &[], &query, 0, &[decision]);
                }
            } else {
                assert!(settled.is_none());
            }
        }
    }
}

// Refresh a settled head while keeping its old value. A value equal to
// the stand-in behaves differently from any other retained value.
fn resource_refresh_views() {
    for (trace, shape, reply) in [
        (
            "resource_text",
            "string",
            Value::str("水\0a retained value longer than inline text"),
        ),
        ("resource_blank", "string", Value::str("")),
        ("resource_number", "number", Value::Number(12.)),
        ("resource_zero", "number", Value::Number(-0.)),
        ("resource_bool", "bool", Value::Bool(true)),
        (
            "resource_list",
            "number[]",
            Value::list(vec![Value::Number(12.)]),
        ),
    ] {
        let source = format!(
            "component App\n  resource answer = read() as shape {shape}\n  action again\n    refresh answer\n  view\n    text \"result\"\n"
        );
        let p = contract::compile(&source).unwrap();
        let mut s = launch(trace, &p, 0., true).unwrap();
        let first = s.take_revision().unwrap();
        s.acknowledge(first.epoch).unwrap();
        let call = s.take_calls().pop().unwrap();
        let stand_in = s.resource_value(0).unwrap().clone();
        for step in 0..3 {
            if step == 1 {
                s.settle_work(call.capability, Some(reply.clone())).unwrap();
            }
            if step == 2 {
                s.action(ActionsId(0), &[]).unwrap();
            }
            if let Some(revision) = s.take_revision() {
                s.acknowledge(revision.epoch).unwrap();
            }
            let (pending, failed, current, value, _) = s.resource_snapshot("answer").unwrap();
            let mut cells=CanonCells::new(&p);
            cells.resource(false, &value, pending, failed, current);
            canonical_snapshot(trace,&p,&s,0.,&[],2,Some(&cells));
            let settled = s.resource_settled_value("answer");
            assert!(!failed);
            if let Some(shown) = settled {
                assert_eq!(shown, &value);
            }
            for _ in 0..2 {
                record(trace, 33, "answeranswer", &[12], &[6], 0, &[0]);
            }
            record(trace, 52, "", &[], &[0, 1, 0, 0, 1], 0, &[failed as u64]);
            let decision = settled.is_some() as u64;
            if !pending {
                record(trace, 51, "", &[], &[0, 0], 0, &[decision]);
                continue;
            }
            record(trace, 51, "", &[], &[1, 0], 0, &[2]);
            if let (Value::Number(a), Value::Number(b)) = (&value, &stand_in) {
                record(
                    trace,
                    51,
                    "",
                    &[],
                    &[1, 0, 1, a.to_bits(), b.to_bits()],
                    0,
                    &[decision],
                );
            } else if let (Value::Bool(a), Value::Bool(b)) = (&value, &stand_in) {
                record(
                    trace,
                    51,
                    "",
                    &[],
                    &[1, 0, 4, *a as u64, *b as u64],
                    0,
                    &[decision],
                );
            } else if let (Some(a), Some(b)) = (value.as_str(), stand_in.as_str()) {
                let text = format!("{a}{b}");
                record(
                    trace,
                    51,
                    &text,
                    &[],
                    &[1, 0, 2, a.len() as u64],
                    0,
                    &[decision],
                );
            } else {
                compare_resource(trace, &value, &stand_in, decision);
            }
        }
    }
}

// Exercise the same failure ordering as page_tests, with the original
// feed declaration and both failure message readers mounted.
fn resource_page_views() {
    let (feed, _) = include_str!("page.contract").split_once("  view:").unwrap();
    let source = feed.replace(
        "  derive rows",
        "  mutation saved as shape number refreshes feed\n  derive rows",
    ) + r#"  action save:
    send saved = write()
  derive headError = match failure(feed) { case some(f) => f.message, case none => "" }
  derive tailError = match failureMore(feed) { case some(f) => f.message, case none => "" }
  view:
    column:
      text headError testId="headError"
      text tailError testId="tailError"
"#;
    let p = contract::compile(&source).unwrap();
    let trace = "resource_pages";
    let mut s = launch(trace, &p, 0., true).unwrap();
    for step in 0..7 {
        match step {
            0 => (),
            1 => {
                let work = s.take_calls().pop().unwrap();
                let page = Value::record(vec![
                    Value::list(vec![Value::Number(0.), Value::Number(1.)]),
                    Value::some(Value::Number(1.)),
                ]);
                s.deliver_answer_at(work.capability, Ok(page), None)
                    .unwrap();
            }
            2 => s.action(ActionsId(0), &[]).unwrap(),
            3 | 5 => {
                let work = s.take_calls().pop().unwrap();
                let detail = if step == 3 {
                    "tail failed"
                } else {
                    "refresh failed"
                };
                let failure = exact_core_data::Failure::new("offline", detail, "");
                let delivered = s
                    .deliver_answer_at(work.capability, Err(failure), None)
                    .unwrap();
                assert!(delivered.answer_committed);
            }
            4 => s.action(ActionsId(1), &[]).unwrap(),
            _ => s.action(ActionsId(2), &[]).unwrap(),
        }
        if let Some(revision) = s.take_revision() {
            s.acknowledge(revision.epoch).unwrap();
        }
        let (asked, head, current, feed_value, message) = s.resource_snapshot("feed").unwrap();
        let failures = s.failed_resources();
        let tail = !head && !failures.is_empty();
        assert_eq!(head, step == 5 || step == 6);
        assert_eq!(tail, step == 3);
        if head || tail {
            let expected = if head {
                "refresh failed"
            } else {
                "tail failed"
            };
            assert_eq!(failures, [("feed".to_owned(), expected.to_owned())]);
            assert_eq!(message.as_deref(), head.then_some(expected));
        }
        record(trace, 33, "feedfeed", &[8], &[4], 0, &[0]);
        for snapshot in [true, false] {
            let target = if head {
                1
            } else if tail && !snapshot {
                2
            } else {
                0
            };
            record(
                trace,
                52,
                "",
                &[],
                &[
                    u64::from(step >= 5),
                    1,
                    1,
                    u64::from(step == 3),
                    snapshot as u64,
                ],
                0,
                &[target],
            );
        }
        for name in ["feed", "saved", "", "fee", "feedé"] {
            let page = s.resource_tail(name);
            let mutation = s.mutation_snapshot(name);
            assert_eq!(page.is_some(), name == "feed");
            assert_eq!(mutation.is_some(), name == "saved");
            if let Some((pending, failure)) = &mutation {
                assert_eq!(*pending, step == 6);
                let mut cells=CanonCells::new(&p);
                cells.resource(true,&feed_value,asked,head,current);
                cells.add(&Value::Bool(*pending));
                cells.add(failure);
                canonical_snapshot(trace,&p,&s,0.,&[],2,Some(&cells));
            }
            for (row, found) in [("feed", page.is_some()), ("saved", mutation.is_some())] {
                let text = format!("{name}{row}");
                let index = if found { 0 } else { u32::MAX as u64 };
                record(
                    trace,
                    33,
                    &text,
                    &[text.len() as u64],
                    &[name.len() as u64],
                    0,
                    &[index],
                );
            }
        }
    }
}

fn compare_resource(trace: &str, a: &Value, b: &Value, decision: u64) {
    let mut bytes = a.to_bytes();
    let split = bytes.len() as u64;
    bytes.extend(b.to_bytes());
    record_bytes(trace, 92, &bytes, &[], &[split], 0, &[decision]);
}

fn structural_cases() {
    let nested = |n| Value::list(vec![Value::some(Value::record(vec![
        Value::str("字\0after"), Value::Number(n), Value::NONE,
    ]))]);
    let cases = [
        nested(0.), nested(-0.), nested(f64::NAN), nested(f64::INFINITY),
        Value::NONE, Value::some(Value::Unit), Value::Unit, Value::Bool(true),
        Value::list(vec![]), Value::record(vec![]), Value::record(vec![Value::NONE]),
        Value::list(vec![Value::NONE]), Value::str("字"), Value::str("宇"),
    ];
    for a in &cases {
        for b in &cases {
            compare_resource("aggregate_pairs", a, b, (a != b) as u64);
        }
    }
}

fn pending_prefix_turn() {
    let p = contract::compile("component App\n  state a = 1\n  state b = true\n  state c = 2\n  state d = \"text\"\n  view\n    text \"direct\"\n").unwrap();
    let trace = "pending_prefix";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let fields = |v:&Value| match v {
        Value::Number(x) => (1, x.to_bits()),
        Value::Bool(v) => (2, u64::from(*v)),
        Value::Unit => (3, 0),
        Value::Option(None) => (4, 0),
        _ => (5, 0),
    };
    let mut order = Vec::new();
    let read = |s:&Session, order:&[u32]| {
        let mut words = vec![order.len() as u64];
        for &id in order {
            let (kind, bits) = fields(s.slot(SlotsId(id)).unwrap());
            words.extend([(kind<<32) | u64::from(id), bits]);
        }
        record(trace, 117, "", &[], &[], 0, &words);
    };
    for (id, value) in [
        (2,Value::Number(-0.)), (0,Value::Option(None)), (1,Value::Unit),
        (3,Value::str("extended string loan 🪴")), (1,Value::Bool(false)), (0,Value::Number(42.)),
    ] {
        let (kind,bits) = fields(&value);
        s.set_slots_direct(&[(SlotsId(id),value)]);
        if !order.contains(&id) { order.push(id); }
        let index = order.iter().position(|&i| i==id).unwrap();
        if kind==5 {
            let wire=s.slot(SlotsId(id)).unwrap().to_bytes();
            record_bytes(trace,118,&wire,&[],&[id.into()],0,&[index as u64]);
            direct_bytes(trace,id,&wire);
        } else {
            record(trace,116,"",&[],&[id.into(),bits,kind],0,&[index as u64]);
        }
        let (tag,raw)=fields(s.slot(SlotsId(id)).unwrap());
        record(trace,31,"",&[],&[id.into()],0,&[1,raw,index as u64,tag]);
        read(&s,&order);
        if id==3 {
            assert!(s.write_slots(Vec::new(),Vec::new()).is_err());
            read(&s,&order);
        }
    }
    s.write_slots(vec![(SlotsId(0),Value::Number(10.))],Vec::new()).unwrap();
    assert_eq!(s.slot(SlotsId(0)).unwrap().as_number(),Some(10.));
    assert_eq!(s.slot(SlotsId(1)).unwrap().as_bool(),Some(false));
    assert_eq!(s.slot(SlotsId(3)).unwrap().as_str(),Some("extended string loan 🪴"));
    record(trace,32,"",&[],&[],0,&[]);
    read(&s,&[]);
}

fn direct_bytes(trace:&str,id:u32,wire:&[u8]) {
    let mut result=vec![wire.len() as u64];
    if wire.len()<=72 {
        for chunk in wire.chunks(8) {
            let mut word=[0;8];
            word[..chunk.len()].copy_from_slice(chunk);
            result.push(u64::from_le_bytes(word));
        }
    }
    record(trace,119,"",&[],&[id.into()],0,&result);
}

fn pending_values_turn() {
    let p=contract::compile("component App\n  state a = \"a\"\n  view\n    text a\n").unwrap();
    let trace="pending_values";
    let mut s=launch(trace,&p,0.,true).unwrap();
    let long="zone 😀".repeat(12);
    for value in [
        Value::str(""),Value::str("é\0字"),Value::str("12345678901234"),Value::str("123456789012345"),
        Value::some(Value::list(vec![Value::NONE,Value::str("hello")])),
        Value::record(vec![Value::Number(-0.),Value::Bool(true),Value::some(Value::Unit)]),
        Value::list(vec![Value::str("repeated long string"), Value::str("repeated long string")]),
        Value::str(&long),
    ] {
        let input=value.to_bytes();
        s.set_slots_direct(&[(SlotsId(0),value)]);
        record_bytes(trace,118,&input,&[],&[0],0,&[0]);
        let observed=s.slot(SlotsId(0)).unwrap().to_bytes();
        assert_eq!(input,observed);
        record(trace,31,"",&[],&[0],0,&[1,0,0,5]);
        direct_bytes(trace,0,&observed);
    }
    s.write_slots(Vec::new(),Vec::new()).unwrap();
    assert_eq!(s.slot(SlotsId(0)).unwrap().as_str(),Some(long.as_str()));
    record(trace,32,"",&[],&[],0,&[]);
    direct_bytes(trace,0,&[]);
    // Reuse the same pending index after commit, including a depth
    // the Rust graph accepts and its persisted plan reader refuses.
    for (depth,width) in [(0,65531),(0,65532),(0,65537),(31,26),(32,30),(63,4),(64,0),(65,1),(64,23)] {
        let mut v=Value::str(&"\0".repeat(width));
        for _ in 0..depth {v=Value::some(v);}
        let expected=v.to_bytes();
        s.set_slots_direct(&[(SlotsId(0),v)]);
        let actual=s.slot(SlotsId(0)).unwrap().to_bytes();
        assert_eq!(actual,expected);
        let decoded=Value::from_bytes(&actual).is_ok();
        let sum=actual.iter().enumerate().map(|(i,&b)|(i as u64+1)*u64::from(b)).sum::<u64>();
        let result=if decoded {[1,actual.len() as u64,sum]}else{[0,0,0]};
        record(&format!("direct_step_{depth}_{width}"),227,"",&[],&[depth as u64,width as u64],0,&result);
    }
    runtime_values(&mut s);
}

fn runtime_values(s:&mut Session) {
    // Derive the constructor order and node payloads from the actual
    // borrowed Rust tree. Text offsets refer to its serialized prefix.
    fn walk(v:&Value,pos:&mut u64,out:&mut Vec<u64>) {
        *pos+=1;
        let (tag,bits)=match v {
            Value::Number(x)=>{*pos+=8;(1,x.to_bits())}
            Value::Bool(x)=>{*pos+=1;(2,u64::from(*x))}
            Value::Unit=>(4,0),
            Value::Option(None)=>(5,0),
            Value::Option(Some(inner))=>{walk(inner,pos,out);(6,1)}
            Value::List(items)|Value::Record(items)=>{
                *pos+=4;
                for child in items.iter() { walk(child,pos,out); }
                (if matches!(v,Value::List(_)) {7}else{8},items.len() as u64)
            }
            _=>{
                let len=v.as_str().unwrap().len() as u64;
                *pos+=4;
                let start=*pos;
                *pos+=len;
                (3,(start<<32)|len)
            }
        };
        out.extend([tag,bits]);
    }
    for (i,bits) in [0x7ff8_0000_0000_babe,0xfff0_0000_0000_0001,0x7ff0_0000_0000_0000,
                     0xfff0_0000_0000_0000,0x8000_0000_0000_0000,1].into_iter().enumerate() {
        for depth in [0,1,65,66,133] {
            let mut value=Value::record(vec![
                Value::list(vec![Value::Number(f64::from_bits(bits)),Value::Bool(i%2==0)]),
                Value::some(Value::str("字\\0")),
                Value::record(vec![]),Value::list(vec![]),Value::NONE,Value::Unit,
                Value::str("inline limit 14+"),Value::Bool(false),
            ]);
            for _ in 0..depth {value=Value::some(value);}
            let wire=value.to_bytes();
            s.set_slots_direct(&[(SlotsId(0),value)]);
            let actual=s.slot(SlotsId(0)).unwrap();
            let bytes=actual.to_bytes();
            assert_eq!(wire,bytes);
            let mut pos=0;
            let mut parts=Vec::new();
            walk(actual,&mut pos,&mut parts);
            assert_eq!(pos,wire.len() as u64);
            let hash=parts.iter().enumerate().fold(0u64,|sum,(k,v)|sum.wrapping_add(v.wrapping_mul(k as u64+1)));
            record_bytes(&format!("runtime_step_{i}_{depth}"),228,&wire,&[],&[0],0,&[pos,parts.len() as u64,hash]);
        }
    }
}
