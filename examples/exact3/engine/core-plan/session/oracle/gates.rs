include!("guard.rs");

fn gate_cases() {
    let absent = 1u64 << 32;
    let slot = |n: u64| (n < absent).then_some(n as usize);
    for kind in 0..4 {
        for flags in 0..16 {
            let out = guard_test::writes(kind, flags);
            record("guard_writes", 79, "", &[], &[kind, flags&1, (flags>>1)&1, (flags>>2)&1, flags>>3], 0, &[out]);
        }
    }
    for derive in [false, true] {
        for router in [0, absent-1, absent] {
            for hold in [1, absent] {
                for reads in [&[][..], &[0], &[1], &[2,3], &[4,absent-1], &[9,1,0]] {
                    let positions = reads.iter().map(|&x| x as usize).collect::<Vec<_>>();
                    let ok = original_before(derive, slot(router), slot(hold), &positions);
                    record("guard_deps", 78, "", reads, &[derive as u64, router, hold], 0, &[ok as u64]);
                }
            }
        }
    }
    let source = r#"routes nav:
  home "/" Home:
    when allowed else redirect other
  other "/other" Other

component App:
  state locked = false
  derive allowed = !locked
  derive whereNow = top(nav).url
  action lock:
    locked = true
  action unlock:
    locked = false
  action backHome:
    nav = go(nav, "/")
  view:
    column:
      text whereNow
      outlet

component Home:
  view:
    text "Home"
component Other:
  view:
    text "Other"
"#;
    let plan = contract::compile(source).unwrap();
    let mut session = launch("guard_turns", &plan, 0., true).unwrap();
    for (action, expected) in [(0,"other"), (1,"other"), (2,"home"), (0,"other")] {
        if let Some(rev) = session.take_revision() { session.acknowledge(rev.epoch).unwrap(); }
        session.action(ActionsId(action), &[]).unwrap();
        let (routes, v) = session.route().unwrap();
        let router = routes.router(v).unwrap();
        assert_eq!(exact_core_eval::routes::top(&router).unwrap().name, expected);
    }
}
