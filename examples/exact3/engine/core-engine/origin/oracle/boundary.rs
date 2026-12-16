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
