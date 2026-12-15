include!("chain.rs");

fn component_cases() {
    let source = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/tests/fixtures/display-length-nested.contract"
    ));
    let p = contract::compile(source).unwrap();
    let trace = "component_chain";
    let s = launch(trace, &p, 0., true).unwrap();
    record_chains(trace, &p, &s, false);
}

fn component_failures() {
    let source = r#"component App:
  resource answer = read() as shape number
  view:
    column:
      Wrapper():
        Child()
      Child()
component Wrapper:
  slot
  view:
    column:
      children
component Child:
  view:
    text "inside"
"#;
    let p = contract::compile(source).unwrap();
    let trace = "resource_components";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let first = s.take_revision().unwrap();
    s.acknowledge(first.epoch).unwrap();
    let call = s.take_calls().pop().unwrap();
    s.settle_work(call.capability, None).unwrap();
    record_chains(trace, &p, &s, true);
}

fn record_chains(trace: &str, p: &Plan, s: &Session, failure: bool) {
    let reader = s.reader();
    let mut defs = vec![p.component_uses.len() as u64];
    defs.extend(p.component_uses.iter().map(|u| u.def.0 as u64));
    defs.extend(p.component_slots.iter().map(|sl| sl.def.0 as u64));
    let mut cases = 0;
    for node in (0..).map_while(|i| reader.node_at(i)) {
        let Some(row) = s.core().repeated_row(node.id) else {
            continue;
        };
        let Some(exact_core::keyed::Scalar::Utf8(address)) = row.fields().first() else {
            continue;
        };
        let chain = read_chain(s, p, node.id);
        let mut answer = vec![chain.len() as u64];
        answer.extend(chain.iter().map(|&id| id as u64));
        if failure {
            assert!(!s.failure_read_target(&[node.id], Some(0), None).unwrap());
            visible_path(trace, p, s, node.id, &chain, false, false);
            record(trace, 52, "", &[], &[1, 1, 0, 0, 0], 0, &[1]);
        }
        record(trace, 64, address, &defs, &[0], 0, &answer);
        cases += 1;
    }
    assert!(cases > 0);
}

// Exercise the original page failure test's four expressions alongside
// a mutation with its own pending, failed and optional failure reads.
fn visible_reads() {
    use exact_core_eval::ResourcePart::{Failed, FailedMore, FailureMore};
    let (feed, _) = include_str!("page.contract").split_once("  view:").unwrap();
    let source = feed.to_owned()
        + "  mutation saved as shape number refreshes feed\n  action save:\n    send saved = write()\n"
        + "  derive saveError = match failure(saved) { case some(f) => f.message, case none => \"\" }\n"
        + include_str!("visible.contract")
        + r#"      text `${pending(saved)}` testId="busy"
      text `${failed(saved)}` testId="failed"
      text saveError testId="saveError"
"#;
    let p = contract::compile(&source).unwrap();
    budget_limits(&p);
    let trace = "resource_reads";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let work = s.take_calls().pop().unwrap();
    let page = Value::record(vec![
        Value::list(vec![Value::Number(0.), Value::Number(1.)]),
        Value::some(Value::Number(1.)),
    ]);
    s.deliver_answer_at(work.capability, Ok(page), None).unwrap();
    for (action, kind) in [(0, 2), (1, 1), (2, 3)] {
        if let Some(rev) = s.take_revision() {
            s.acknowledge(rev.epoch).unwrap();
        }
        s.action(ActionsId(action), &[]).unwrap();
        let work = s.take_calls().pop().unwrap();
        let error = exact_core_data::Failure::new("offline", "failed", "");
        assert!(s.deliver_answer_at(work.capability, Err(error), None).unwrap().answer_committed);
        for (name, event) in [
            ("head", Failed as u64), ("headError", 9),
            ("tail", FailedMore as u64), ("tailError", FailureMore as u64),
            ("busy", 10), ("failed", 11), ("saveError", 12),
        ] {
            let slot = s.target(name).unwrap();
            let sees = s.failure_read_target(&[slot], (kind != 3).then_some(0), (kind == 3).then_some(0)).unwrap();
            if kind != 3 {
                record(trace, 52, "", &[], &[(kind == 1) as u64, 1, 1, (kind == 2) as u64, 0], 0, &[kind]);
            }
            visible_path(trace, &p, &s, slot, &[], sees, false);
            if name.ends_with("Error") {
                record_enter(trace, &p, 0, 65_536, true);
            }
            record(trace, 65, "", &[], &[kind, 0, event, 0, 0], 0, &[sees as u64]);
        }
    }
}

// A nested use passes the error through a nonzero argument offset.
// Both instances share the same definitions and have different callers.
fn component_arguments() {
    let source = r#"component App:
  resource answer = read() as shape number
  derive problem = match failure(answer) { case some(f) => f.message, case none => "" }
  view:
    column:
      Wrapper(tag="first", detail=problem)
      Wrapper(tag="second", detail="unchanged")
      Child(tag="other", detail="other")
component Wrapper(tag: string, detail: string):
  view:
    column:
      Child(tag=tag, detail=detail)
      Child(tag=`alt-${tag}`, detail="sample")
component Child(tag: string, detail: string):
  view:
    text detail testId=tag
"#;
    let p = contract::compile_at_tier(source, contract::ComponentTier::Frames).unwrap();
    let trace = "resource_arguments";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let first = s.take_revision().unwrap();
    s.acknowledge(first.epoch).unwrap();
    let call = s.take_calls().pop().unwrap();
    s.settle_work(call.capability, None).unwrap();
    for name in ["first", "second"] {
        let slot = s.target(name).unwrap();
        let chain = read_chain(&s, &p, slot);
        let row = s.core().repeated_row(slot).unwrap();
        let exact_core::keyed::Scalar::Utf8(address) = &row.fields()[0] else { panic!() };
        let mut defs = vec![p.component_uses.len() as u64];
        defs.extend(p.component_uses.iter().map(|u| u.def.0 as u64));
        defs.extend(p.component_slots.iter().map(|sl| sl.def.0 as u64));
        assert_eq!(chain.len(), 2);
        let sees = s.failure_read_target(&[slot], Some(0), None).unwrap();
        assert_eq!(sees, name == "first");
        visible_path(trace, &p, &s, slot, &chain, sees, false);
        record(trace, 52, "", &[], &[1, 1, 0, 0, 0], 0, &[1]);
        record(trace, 64, address, &defs, &[0], 0, &[2, chain[0] as u64, chain[1] as u64]);
        let mut ranges = Vec::new();
        for &id in &chain {
            let u = p.component_use(exact_plan::ComponentUsesId(id));
            let def = p.component_def(u.def);
            ranges.extend([def.props.start as u64, def.props.len as u64, u.args.start as u64, u.args.len as u64]);
        }
        for (i, &id) in chain.iter().enumerate().rev() {
            let u = p.component_use(exact_plan::ComponentUsesId(id));
            let def = p.component_def(u.def);
            let detail = def.props.iter().nth(1).unwrap();
            let arg = u.args.iter().nth(1).unwrap();
            let depth = (chain.len() - i - 1) as u8;
            record_enter(trace, &p, depth, 65_536 - u32::from(depth), true);
            record(trace, 66, "", &ranges[..4*(i+1)], &[detail.0 as u64], 0, &[((i as u64+1)<<32)|arg.0 as u64]);
        }
        if sees {
            record_enter(trace, &p, 2, 65_534, true);
            record(trace, 65, "", &[], &[1, 0, 9, 0, 0], 0, &[1]);
        }
    }
}

include!("budget.rs");

fn record_enter(trace: &str, plan: &Plan, depth: u8, remaining: u32, present: bool) {
    assert!(!plan.derives.is_empty());
    let index = if present { 0 } else { plan.derives.len() as u32 };
    let mut budget = Budget { plan, depth, remaining };
    let result = match budget.enter(index, 23) {
        Ok(()) => ((budget.depth as u64) << 32) | budget.remaining as u64,
        Err(Trap::CallDepth { pc: 23 }) => 1,
        Err(Trap::Malformed { pc: 23 }) => 2,
        Err(Trap::IterationLimit { pc: 23 }) => 3,
        other => panic!("unexpected budget result {other:?}"),
    };
    record(trace, 67, "", &[], &[depth as u64, remaining as u64, present as u64], 0, &[result]);
}

fn budget_limits(p: &Plan) {
    let trace = "observer_guards";
    let _s = launch(trace, p, 0., true).unwrap();
    for depth in [0, 1, 63, 64] {
        for remaining in [0, 1, 65_536, u32::MAX] {
            for present in [false, true] {
                record_enter(trace, p, depth, remaining, present);
            }
        }
    }
}
