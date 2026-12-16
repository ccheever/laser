use exact_core_engine::{CoreEngine, HostInputs};
use exact_engine_api::*;
use exact_plan::Plan;
use std::io::Write;
include!("fixtures.in");

#[test]
fn harvest() {
    let mut out = std::fs::File::create(std::env::var("ORIGIN_CAPTURE").unwrap()).unwrap();
    hook_vectors(&mut out);
    reload_vectors(&mut out);
    companions(&mut out);
    inspection(&mut out);
    boundary_observations();
    let plan = compile(DRAFT);
    let mut engine = CoreEngine::new(&plan, 3, host()).unwrap();
    writeln!(
        out,
        "clock 0 0 {} {} 0",
        engine.clock_to(0.) as u32,
        engine.now_ms().to_bits()
    )
    .unwrap();
    engine.open("/").unwrap();
    let mut seed = 375u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let dark = seed & 0x10000 != 0;
        writeln!(
            out,
            "dark {} {} {} {}",
            engine.platform_dark() as u8,
            dark as u8,
            engine.set_platform_dark(dark) as u8,
            engine.platform_dark() as u8
        )
        .unwrap();
    }
    for t in [
        -0.,
        -1.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        9007199254740992.,
        4.,
        5.,
        12.,
        3.,
    ] {
        let start = engine.now_ms().to_bits();
        let verdict = engine.clock_to(t);
        writeln!(
            out,
            "clock 1 {} {} {} {}",
            t.to_bits(),
            verdict as u32,
            engine.now_ms().to_bits(),
            start
        )
        .unwrap();
    }
}

fn hook_vectors(out: &mut std::fs::File) {
    use exact_plan::{SlotsId, Value};
    let mut engine = CoreEngine::new(compile(COUNT), 1, host()).unwrap();
    let mut invoked = false;
    let ended = engine.apply_origin_writes(99, vec![], vec![], || {
        invoked = true;
        vec![]
    });
    writeln!(out, "write 0 0 0 {} {}", ended as u32, invoked as u8).unwrap();
    engine.open("/").unwrap();
    engine.act_by_name("bump", &[]).unwrap();
    for (ticket, value, has_facts) in [
        (99, Value::str("not-a-number"), true),
        (100, Value::Number(2.), false),
        (101, Value::str("bad"), false),
    ] {
        let valid = matches!(&value, Value::Number(_));
        invoked = false;
        let verdict = engine.apply_origin_writes(ticket, vec![(SlotsId(0), value)], vec![], || {
            invoked = true;
            if has_facts {
                vec![(SlotsId(1), Value::Bool(true))]
            } else {
                vec![]
            }
        });
        writeln!(
            out,
            "write 1 {} {} {} {}",
            valid as u8, has_facts as u8, verdict as u32, invoked as u8
        )
        .unwrap();
    }
    let mut account = CoreEngine::new_with_accounts(compile(ACCOUNT), 2, host()).unwrap();
    account.open("/").unwrap();
    let seal = account.account_seal().unwrap().len();
    let calls = account.take_calls();
    let cap = &calls[0].capability;
    let payload = Value::record(vec![
        Value::str("signed-in"),
        Value::str("user-1"),
        Value::str(""),
    ])
    .to_bytes();
    for _ in 0..2 {
        let admitted = account.admits_reply(cap).err().unwrap_or(Verdict::Accepted);
        let mut saw = false;
        let result =
            account.deliver_recorded(cap, Reply::Called(Ok(payload.clone())), |_| saw = true);
        writeln!(
            out,
            "reply {} {} {} {} {}",
            seal,
            admitted as u32,
            saw as u8,
            result.is_ok() as u8,
            result.unwrap_or_else(|v| v) as u32
        )
        .unwrap();
    }
    let mut draft = CoreEngine::new(compile(DRAFT), 3, host()).unwrap();
    for (id, text) in [("draft", ""), ("draft", "hello"), ("missing", "x")] {
        if text == "hello" {
            draft.open("/").unwrap();
        }
        let result = draft.type_from_host(id, text.into());
        let code = match result {
            Ok(None) => 7,
            Ok(Some(false)) => 6,
            Ok(Some(true)) => 10,
            Err(v) => 100 + v as u32,
        };
        writeln!(
            out,
            "field {} {} {}",
            draft.is_open() as u8,
            (id == "draft") as u8,
            code
        )
        .unwrap();
    }
}

fn terminal(source: &str, id: u64, width: f32, height: f32) -> CoreEngine {
    CoreEngine::open_terminal(
        contract::compile(source).unwrap(),
        id,
        Box::new(Cell),
        Viewport {
            width,
            height,
            font: 16.,
        },
        exact_core_link::terminal(),
    )
    .unwrap()
}

fn reload_vectors(out: &mut std::fs::File) {
    use exact_core_engine::TerminalSurfaceSample;
    let sample = TerminalSurfaceSample::default;
    let mut engine = terminal(GRID, 1, 640., 384.);
    let refreshed = engine.refresh_terminal_sources(&[]).unwrap();
    let tickets = engine.drain_terminal_live_tickets();
    writeln!(out, "refresh 0 {} {}", refreshed as u8, tickets.len()).unwrap();
    let error = engine
        .open_terminal_with_surface("/gone", sample())
        .unwrap_err();
    assert_eq!(error, "open / for a plan without routes (got /gone)");
    writeln!(out, "launch 3 {}", engine.is_open() as u8).unwrap();
    let error = engine.open_terminal_with_surface("", sample()).unwrap_err();
    assert_eq!(error, "open / for a plan without routes (got )");
    writeln!(out, "launch 1 {}", engine.is_open() as u8).unwrap();
    let initial = engine.open_terminal_with_surface("/", sample()).unwrap();
    writeln!(out, "launch 2 {}", engine.is_open() as u8).unwrap();
    let refreshed = engine.refresh_terminal_sources(&[]).unwrap();
    writeln!(
        out,
        "refresh 1 {} {}",
        refreshed as u8,
        engine.drain_terminal_live_tickets().len()
    )
    .unwrap();
    assert!(engine.dispatch_terminal_key(None, None, "t").unwrap());
    let (fresh, _, report) = engine
        .reload_terminal_plan(compile(GRID), 2, &initial, sample())
        .unwrap();
    assert_eq!(engine.slot_by_name("dim"), fresh.slot_by_name("dim"));
    assert_eq!(engine.session(), 1);
    writeln!(
        out,
        "reload 1 2 {} {} {}",
        fresh.is_open() as u8,
        report.route_reset as u8,
        report.carried_slots.len()
    )
    .unwrap();
    let mut routed = terminal(ROUTED, 3, 640., 384.);
    let init = routed
        .open_terminal_with_surface("/detail", sample())
        .unwrap();
    let (fresh, _, report) = routed
        .reload_terminal_plan(compile(GRID), 4, &init, sample())
        .unwrap();
    assert!(routed.is_open() && routed.session() == 3);
    writeln!(
        out,
        "reload 1 3 {} {} {}",
        fresh.is_open() as u8,
        report.route_reset as u8,
        report.carried_slots.len()
    )
    .unwrap();
    let closed = terminal(GRID, 5, 640., 384.);
    let (fresh, _, report) = closed
        .reload_terminal_plan(compile(GRID), 6, &[], sample())
        .unwrap();
    writeln!(
        out,
        "reload 0 1 {} {} {}",
        fresh.is_open() as u8,
        report.route_reset as u8,
        report.carried_slots.len()
    )
    .unwrap();
}

const ROUTED: &str = r#"routes nav
  home "/" Home
    detail "/detail" Detail
  notfound NotFound

component App
  view
    main navigationKey=`${top(nav).id}` width="100%" height="100%"
      outlet
component Home
  view
    text "Home"
component Detail
  view
    text "Detail"
component NotFound
  props
    url: string
  view
    text url
"#;

fn companions(out: &mut std::fs::File) {
    use exact_engine_api::Acknowledgement;
    let mut engine = terminal(GRID, 1, 640., 384.);
    engine.open("/").unwrap();
    let mut previous = None;
    let mut snapshot = exact_scene::Snapshot::default();
    for chord in ["", "z", "t", ""] {
        let acted = if chord.is_empty() {
            false
        } else {
            engine.dispatch_terminal_key(None, None, chord).unwrap()
        };
        let result = engine
            .take_revision_with_terminal(previous.as_ref())
            .unwrap();
        let kind = match chord {
            "z" => 1,
            "t" => 2,
            _ => 0,
        };
        if let Some((rev, comp)) = result {
            let dim = comp
                .nodes
                .values()
                .find(|m| m.test_id.as_deref() == Some("dim"))
                .unwrap();
            writeln!(
                out,
                "grid {} {} {} {} {} {}",
                kind,
                acted as u8,
                previous.is_some() as u8,
                comp.revision,
                dim.opacity.to_bits(),
                dim.white_space
            )
            .unwrap();
            snapshot.apply(&rev).unwrap();
            assert_eq!(
                engine.acknowledge(Acknowledgement {
                    session: rev.header.session,
                    generation: rev.header.generation,
                    revision: rev.header.revision
                }),
                Verdict::Accepted
            );
            previous = Some(comp);
        } else {
            writeln!(
                out,
                "grid {} {} {} 0 0 0",
                kind,
                acted as u8,
                previous.is_some() as u8
            )
            .unwrap();
        }
    }
    let mut list = terminal(LIST, 1, 300., 120.);
    list.open("/").unwrap();
    let (rev, comp) = list.take_revision_with_terminal(None).unwrap().unwrap();
    let found = comp
        .nodes
        .values()
        .any(|m| m.test_id.as_deref() == Some("row-1"));
    writeln!(
        out,
        "list {} {} {} {}",
        rev.header.revision,
        comp.revision,
        found as u8,
        list.scrollable().len()
    )
    .unwrap();
    let plan = contract::compile(ABSOLUTE).unwrap();
    let admission = exact_core_link::terminal().admit(&plan).unwrap();
    assert!(admission
        .missing
        .contains_key("layout.positioned-viewport-geometry"));
}

fn inspection(out: &mut std::fs::File) {
    let mut engine = CoreEngine::new(compile(COUNT), 12, host()).unwrap();
    let mut opened = false;
    for _ in 0..2 {
        if opened {
            engine.open("/").unwrap();
        }
        let mut ids = Vec::new();
        let state = engine.test_identifiers(None, |slot, node, name| {
            ids.push((slot, node, name.to_owned()))
        });
        let unchanged =
            engine.test_identifiers(state, |_, _, _| panic!("revisited unchanged epoch"));
        assert!(unchanged.is_none());
        let present = engine.slot_by_name("count").is_some();
        let listed = ids.iter().any(|entry| entry.2 == "bump");
        let actor = engine.act_by_name("missing", &[]).unwrap_err();
        assert_eq!(
            actor,
            if opened {
                "unknown action missing"
            } else {
                "session ended"
            }
        );
        writeln!(
            out,
            "inspect {} {} {} {} {}",
            opened as u8,
            engine.session(),
            state.is_some() as u8,
            present as u8,
            listed as u8
        )
        .unwrap();
        opened = true;
    }
    for i in 0..5 {
        engine.record_external_delivery(i, Verdict::AppRefused);
    }
    let n = engine.call_turns(0).count();
    for start in [0, 1, n as u64 - 1, n as u64, n as u64 + 1, u64::MAX] {
        let turns = engine.call_turns(start).count();
        let heads = engine.call_turn_heads(start).count();
        writeln!(out, "log {n} {start} {turns} {heads}").unwrap();
    }
    let before = engine.scene_generation();
    engine.restore_scene_generation(0);
    assert_eq!(before, engine.scene_generation());
    for generation in [1, 0, 42, u32::MAX] {
        let old = engine.scene_generation();
        engine.restore_scene_generation(generation);
        writeln!(
            out,
            "generation {old} {generation} {}",
            engine.scene_generation()
        )
        .unwrap();
    }
    let mut draft = CoreEngine::new(compile(DRAFT), 13, host()).unwrap();
    draft.open("/").unwrap();
    for size in [0, 1, 2, 16, 17] {
        let events = (0..size)
            .map(|node| Event::Text {
                node,
                text: node.to_string(),
            })
            .collect();
        draft.restore_posted_events(events);
        let drained = draft.take_posted_events();
        for (i, event) in drained.iter().enumerate() {
            assert!(matches!(event,Event::Text{node,..} if *node==i as u32));
        }
        writeln!(
            out,
            "queue {} {} {}",
            size,
            drained.len(),
            draft.take_posted_events().len()
        )
        .unwrap();
    }
}
