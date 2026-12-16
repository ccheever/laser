include!("access.rs");

fn callback_cases() {
    use exact_core_eval::Demand::{self, *};
    for kind in 0..4 {
        for bits in 0..32 {
            for slots in [&[1,3][..], &[1,2,3]] {
                let out = access::run(kind, bits, slots);
                record("access", 80, "", slots, &[kind, bits, 2], 0, &[out]);
            }
        }
    }
    let table = [Observe, More, Retry, MoreOrRetry, Refresh];
    for a in 0..5 {
        for b in 0..5 {
            let mut requests = std::collections::BTreeMap::<u64,Demand>::new();
            let mut input = Vec::new();
            for (resource, tag) in [(7u64, a), (u32::MAX as u64, b), (0, 1), (7, b), (0, 2)] {
                let v = table[tag];
                requests.entry(resource).and_modify(|x| *x = x.merge(v)).or_insert(v);
                input.push((resource << 32) | tag as u64);
            }
            let mut out = vec![requests.len() as u64];
            for (id, tag) in requests {
                out.push((id << 32) | table.iter().position(|v| *v == tag).unwrap() as u64);
            }
            record("demands", 81, "", &input, &[], 0, &out);
            let mut wide = std::collections::BTreeMap::<u64,Demand>::new();
            input.clear();
            for (resource, tag) in [(1u64<<32, a), (u64::MAX, b), (0, 1),
                                    (1u64<<32, b), (u32::MAX as u64, 2), (u64::MAX, 1)] {
                let v = table[tag];
                wide.entry(resource).and_modify(|x| *x = x.merge(v)).or_insert(v);
                input.extend([resource, tag as u64]);
            }
            let mut out = vec![wide.len() as u64];
            for (id, tag) in wide {
                out.extend([id, table.iter().position(|v| *v == tag).unwrap() as u64]);
            }
            record("wide_demands", 146, "", &input, &[], 0, &out);
        }
    }
}

fn scalar_intents() {
    let source = r#"component App:
  state n = 1
  state active = true
  state other = false
  state unused = "kept"
  action swap:
    n = active ? n + 1 : n - 1
    active = !other
    other = false
  action set(on: bool, value: number):
    active = on
    n = on ? value : n
    other = value < 0
  view:
    text "ok"
"#;
    let p = contract::compile(source).unwrap();
    declaration_cases(&p);
    body_cases(&p);
    run_reference::linked_actions(&p);
    let trace = "scalar_intents";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let project = |v:&Value| match v {
        Value::Bool(v) => (1, *v as u64),
        Value::Number(v) => (0, v.to_bits()),
        _ => (2, 0),
    };
    for (action, params) in [
        (0, vec![]),
        (1, vec![Value::Bool(false),Value::Number(-2.)]),
        (0, vec![]),
        (1, vec![Value::Bool(true),Value::Number(-0.)]),
        (1, vec![Value::Bool(true),Value::Number(99.)]),
        (0, vec![]),
    ] {
        if let Some(rev) = s.take_revision() { s.acknowledge(rev.epoch).unwrap(); }
        let row = &p.actions[action as usize];
        let code = p.code(row.body);
        let mut bytes = code.to_vec();
        let mut data = Vec::new();
        for v in (0..p.slots.len()).map(|i| s.slot(SlotsId(i as u32)).unwrap()).chain(&params) {
            let (tag, bits) = project(v);
            bytes.push(tag);
            data.push(bits);
        }
        data.extend(row.writes.iter().map(|i| u64::from(p.write(i).slot.0)));
        s.action(ActionsId(action), &params).unwrap();
        let mut reader = exact_plan::bytes::Reader::new(code);
        let mut output = vec![0];
        while !reader.is_empty() {
            let pc = reader.position();
            let (op, args) = exact_core_eval::instruction(&mut reader).unwrap();
            if op != exact_plan::Opcode::StoreSlot { continue; }
            let slot = SlotsId(args[0] as u32);
            let (tag,bits) = project(s.slot(slot).unwrap());
            let site = s.last_write_pc(slot).unwrap();
            assert_eq!(site, (u64::from(action)<<32) | pc as u64);
            output[0] += 1;
            output.extend([(u64::from(tag)<<32) | args[0], bits, site]);
        }
        assert_eq!(output[0],3);
        record_bytes(trace, 82, &bytes, &data, &[u64::from(action),p.actions.len() as u64,
            u64::from(row.params.len),params.len() as u64,p.slots.len() as u64,code.len() as u64],0,&output);
    }
}

fn declaration_cases(plan: &exact_plan::Plan) {
    use exact_plan::{WritesRange, WritesRow, SlotsId};
    fn run(label:&str, plan:&exact_plan::Plan, actions:&[WritesRange], writes:&[WritesRow]) {
        let session=launch(label,plan,0.,true).unwrap();
        assert!(session.open_modals().is_some());
        record(label,173,"",&[],&[actions.len() as u64,writes.len() as u64],0,&[]);
        let mut words=actions.iter().map(|r|u64::from(r.start)|(u64::from(r.len)<<32)).collect::<Vec<_>>();
        words.extend(writes.iter().map(|r|u64::from(r.slot.0)));
        for (page,part) in words.chunks(48).enumerate() {
            record(label,174,"",part,&[(48*page) as u64],0,&[]);
        }
        for (i,range) in actions.iter().enumerate() {
            let slots: Vec<_>=range.iter().map(|id|u64::from(writes[id.0 as usize].slot.0)).collect();
            for (p,part) in slots.chunks(9).enumerate() {
                let mut out=vec![part.len() as u64];
                out.extend(part);
                record(label,176,"",&[],&[i as u64,(9*p) as u64],0,&out);
            }
            record(label,176,"",&[],&[i as u64,slots.len() as u64],0,&[0]);
            for kind in 0..4 {
                for bits in 0..32 {
                    let result=access::run(kind,bits,&slots);
                    let action=if bits&1==0 {u64::MAX} else {i as u64};
                    record(label,175,"",&[],&[action,kind,bits>>1,2],0,&[result]);
                }
            }
        }
    }
    run("declaration_plan",plan,&plan.actions.iter().map(|a|a.writes).collect::<Vec<_>>(),&plan.writes);
    let writes:Vec<_>=(0..60).map(|i|WritesRow{slot:SlotsId(match i {
        0=>u32::MAX, 1|3|18|59=>2, 20=>0, _=>i+100
    })}).collect();
    let ranges=[(0,0),(0,1),(1,1),(2,9),(9,9),(9,10),(0,60),(59,1),(60,0)]
        .map(|(start,len)|WritesRange{start,len});
    run("declaration_pages",plan,&ranges,&writes);
}

// Compare both indexes to the Rust table shapes in state.rs. Use the
// linked evaluator's actual pc and operand pairs, including instructions
// spread across the input and result page boundaries.
fn body_cases(plan: &exact_plan::Plan) {
    use exact_core_eval::Step;
    use std::{collections::BTreeMap, rc::Rc};
    let label = "step_tables";
    let _session = launch(label, plan, 0., true).unwrap();
    let mut sparse = BTreeMap::<u32, Rc<[Step]>>::new();
    let mut actions = Vec::new();
    for row in &plan.actions {
        actions.push(exact_core_eval::lower(plan.code(row.body)).unwrap());
    }
    let mut long = Vec::new();
    let run = actions[0][0].run;
    for i in 0..53 {
        long.push(Step { run, pc: usize::MAX - i, operand: u64::MAX - 2*i as u64 });
    }
    sparse.insert(0, Rc::from([]));
    sparse.insert(17, long.into());
    sparse.insert(24, Rc::from([]));
    sparse.insert(u32::MAX, exact_core_eval::lower(plan.code(plan.actions[1].body)).unwrap().into());
    actions.push(Vec::new());
    let mut offset = 0;
    for kind in 0..=1 {
        let rows: Vec<(u32, &[Step])> = if kind == 0 {
            sparse.iter().map(|(i, v)| (*i, &v[..])).collect()
        } else {
            actions.iter().enumerate().map(|(i, v)| (i as u32, &v[..])).collect()
        };
        record(label, 177, "", &[], &[kind, rows.len() as u64], 0, &[]);
        let mut start = 0;
        for &(id, steps) in &rows {
            record(label, 178, "", &[], &[kind, id.into(), steps.len() as u64], 0, &[]);
            for part in steps.chunks(24) {
                let pairs: Vec<_> = part.iter().flat_map(|s| [s.pc as u64, s.operand]).collect();
                record(label, 179, "", &pairs, &[kind, start], 0, &[]);
                start += part.len() as u64;
            }
        }
        let mut base = offset + start;
        for &(id, steps) in rows.iter().rev() {
            base -= steps.len() as u64;
            for at in (0..steps.len()).step_by(4).chain([steps.len()]) {
                let mut out = vec![steps.len() as u64 + 1, base + at as u64];
                out.extend(steps[at..].iter().take(4).flat_map(|s| [s.pc as u64, s.operand]));
                record(label, 180, "", &[], &[kind, id.into(), at as u64], 0, &out);
            }
        }
        assert_eq!(base, offset);
        offset += start;
    }
    for id in [1u32, 16, 18, 23, 100, u32::MAX-1] {
        assert!(sparse.get(&id).is_none());
        record(label, 180, "", &[], &[0, id.into(), 0], 0, &[0]);
    }
    record(label, 180, "", &[], &[1, actions.len() as u64, 0], 0, &[0]);
    record(label, 180, "", &[], &[0, 17, 52], 0, &[54, 52, (usize::MAX-52) as u64, u64::MAX-104]);
}
