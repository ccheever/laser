// The small method trace has no K stand-in for these typed payloads.
// Compare their externally visible results on real stock and bound engines.
fn boundary_observations() {
    let mut out = std::fs::File::create(std::env::var("ORIGIN_BOUNDARY").unwrap()).unwrap();
    let plan = compile(ACCOUNT);
    let mut e = CoreEngine::new_with_accounts(&plan, 7, host()).unwrap();
    assert_eq!(e.plan().encode(), plan.encode());
    writeln!(
        out,
        "sources {:?} {}",
        e.own_app_sources(),
        CoreEngine::has_app_sources(&plan)
    )
    .unwrap();
    e.set_boot_clock(15.25);
    let lent = e.lend_uncaptured_clock(Box::new(|| 15.25));
    e.open("/").unwrap();
    let wall = e.wall_time();
    writeln!(
        out,
        "clock {:?} {} {} {}",
        lent,
        e.now_ms().to_bits(),
        wall.0.to_bits(),
        wall.1.to_bits()
    )
    .unwrap();
    e.set_action_hook(None);
    writeln!(out, "enable {:?}", e.enable_accounts().map(|s| s.len())).unwrap();
    writeln!(
        out,
        "missing {:?} {:?} {:?}",
        e.derive_by_name("missing"),
        e.resource_by_name("missing"),
        e.failed_resources()
    )
    .unwrap();
    e.push_log("origin observation".into());
    writeln!(out, "journal {:?}", e.journal_lines()).unwrap();
    writeln!(
        out,
        "turn {} {:?} {} {}",
        e.latest_turn().is_some(),
        e.call_refusal(4242),
        e.take_ticket_visits(true),
        e.take_ticket_visits(false)
    )
    .unwrap();
    writeln!(out, "sites {:?}", e.development_sites(&[255, 0, 1])).unwrap();
    writeln!(out, "images {:?}", e.image_nodes()).unwrap();
    let mut d = CoreEngine::new(compile(DRAFT), 8, host()).unwrap();
    d.open("/").unwrap();
    let target = exact_scene::Target::new(1, 99, 0);
    let initial = d.field_edit_queued(target);
    d.restore_posted_events(vec![Event::Text {
        node: 99,
        text: "new".into(),
    }]);
    writeln!(out, "field {} {}", initial, d.field_edit_queued(target)).unwrap();
    d.take_posted_events();
    let replay = d.replay_journal_event(Event::Clock { by_ms: Some(1.) }, None, false);
    writeln!(out, "replay {:?} {}", replay, d.finish_journal_replay()).unwrap();
    let mut t = terminal(GRID, 9, 640., 384.);
    t.open("/").unwrap();
    writeln!(
        out,
        "surface {:?} {:?} {:?} {:?} {:?} {}",
        t.open_modals(),
        t.update_terminal_surface(Default::default()),
        t.drain_terminal_commands(),
        t.close_terminal_modal_silently("absent"),
        t.dismiss_terminal_modal("absent", None),
        t.drain_terminal_live_tickets().len()
    )
    .unwrap();
}

#[cfg(exact_native)]
#[test]
fn native_observation() {
    let mut e = CoreEngine::new(compile(DRAFT), 81, host()).unwrap();
    e.open("/").unwrap();
    assert_eq!(
        e.post_observation(ShownInput::text(1, "x".into(), false)),
        Verdict::AppRefused
    );
    let record = exact_scene::Observation {
        session: 81,
        generation: 1,
        revision: 1,
        node: 1,
        node_generation: 0,
        interaction: 1,
        kind: exact_scene::Observed::Value as u32,
        phase: exact_scene::Phase::Changed as u32,
        value_offset: 0,
        value_count: 1,
    };
    assert_eq!(
        e.post_observation(ShownInput::observation(record, vec![97], true)),
        Verdict::Queued
    );
}

// Exercise compaction across repeated loans, then append into the retained
// suffix. Read indices from actual Turn payloads on both implementations.
#[test]
fn turn_loans() {
    let mut e = CoreEngine::new(compile(DRAFT), 84, host()).unwrap();
    let mut seed = 0x645A_297B_u64;
    let mut expected = Vec::new();
    assert!(e.latest_turn().is_none());
    e.forget_turns(u64::MAX);
    for index in 0..512_u64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        e.record_external_delivery(index, Verdict::AppRefused);
        expected.push(index);
        let before = match index % 8 {
            0 => u64::MAX,
            1 => 0,
            2 => index,
            _ => (seed >> 32) % (index + 2),
        };
        e.forget_turns(before);
        expected.retain(|&i| i >= before || i == index);
        for from in [0, before, index, u64::MAX] {
            let suffix: Vec<_> = expected.iter().copied().filter(|&i| i >= from).collect();
            assert_eq!(e.call_turns(from).map(|t| t.index).collect::<Vec<_>>(), suffix);
            assert_eq!(e.call_turn_heads(from).map(|t| t.index).collect::<Vec<_>>(), suffix);
        }
        assert_eq!(e.latest_turn().unwrap().index, index);
    }
}

#[test]
fn terminal_without_data() {
    let mut engine = CoreEngine::<false>::open_terminal(
        compile(GRID), 85, Box::new(Cell),
        Viewport { width: 640., height: 384., font: 16. },
        exact_core_link::terminal(),
    ).unwrap();
    assert!(!engine.is_open());
    assert!(engine.open_terminal_with_surface("/gone", Default::default()).is_err());
    assert!(!engine.is_open());
    let inits = engine.open_terminal_with_surface("/", Default::default()).unwrap();
    let (fresh, _, report) = engine.reload_terminal_plan(
        compile(GRID), 86, &inits, Default::default(),
    ).unwrap();
    assert!(!report.route_reset);
    for (e, id) in [(&engine, 85), (&fresh, 86)] {
        assert!(e.is_open());
        assert_eq!(e.session(), id);
        let turn = e.latest_turn().unwrap();
        assert_eq!(turn.index, 0);
        assert!(turn.released.is_empty() && turn.cancelled.is_empty());
    }
    engine.retire_step();
    assert!(!engine.is_open());
    assert!(fresh.is_open());
}

// A published frame is read by an action, which also enqueues a host
// command. Both results must cross the actual engine boundaries.
#[test]
fn published_action() {
    let source = r#"component App
  state measured = 0
  action read
    measured = frame("pane").width
    setScheme("dark")
  view
    column
      view id="pane" width=120 height=40
      button "Read" press=read testId="read"
      text measured.toString()
"#;
    let mut engine = CoreEngine::new(compile(source), 87, host()).unwrap();
    engine.open("/").unwrap();
    let h = engine.take_revision().unwrap().unwrap().header;
    let ack = Acknowledgement::new(h.session, h.revision, h.generation);
    assert_eq!(engine.acknowledge(ack), Verdict::Accepted);
    let Answered::Node(Some(node)) = engine.sync(Question::Find { test_id: "read".into() }).unwrap()
        else { panic!("missing read button") };
    assert_eq!(engine.post(Event::Press { node }), Verdict::Queued);
    assert_eq!(engine.run(), Verdict::Accepted);
    assert_eq!(engine.slot_by_name("measured"), Some(&exact_plan::Value::Number(120.)));
    assert_eq!(engine.drain_terminal_commands(), vec![("setScheme".into(), vec![exact_plan::Value::str("dark")])]);
    assert!(engine.drain_terminal_commands().is_empty());
}
