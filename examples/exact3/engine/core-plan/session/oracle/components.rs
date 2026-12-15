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
            record(trace, 52, "", &[], &[1, 1, 0, 0, 0], 0, &[1]);
        }
        record(trace, 64, address, &defs, &[0], 0, &answer);
        cases += 1;
    }
    assert!(cases > 0);
}
