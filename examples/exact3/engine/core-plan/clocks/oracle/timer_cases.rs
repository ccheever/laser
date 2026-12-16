#[test]
fn cp_clock_timer_vectors() {
    use crate::{boot_linked, Constraints, DYNAMIC};
    let compiled = contract::compile(
        r#"component App
  state ticks = 0
  state active = false
  action tick
    ticks = ticks + 1
  action enable
    active = true
  task pulse mount
    every(100, tick)
  task gated when active
    every(100, tick)
  view
    text `${ticks.toString()}`
"#,
    )
    .unwrap();
    let mut plan = Plan::decode(&compiled.encode()).unwrap();
    let mut session = boot_linked::<true, { u32::MAX }>(
        &plan,
        1,
        Constraints::new(320, 240),
        "/",
        1000.,
        DYNAMIC,
    )
    .unwrap();
    let initial = session.state.as_ref().unwrap().timers[0].clone();
    // PlanBuilder normally writes interval 0 for change tasks. Author
    // the wire rows independently and decode them before running init.
    for ms in [0, 1, 2] {
        let mut hand = compiled.clone();
        let row = &mut hand.timers[0];
        row.once = true;
        row.change = true;
        row.keyed = true;
        row.interval_ms = ms;
        let decoded = Plan::decode(&hand.encode());
        if ms == 0 {
            assert_eq!(decoded.unwrap().timers[0].interval_ms, 0);
        } else {
            assert!(matches!(
                decoded,
                Err(exact_plan::PlanError::TimerWait { timer: 0 })
            ));
        }
        // init also accepts a Plan directly, before wire admission.
        let row = &hand.timers[0];
        assert!(row.once && row.change && !row.gated && row.keyed && !row.frame);
        assert_eq!(row.interval_ms, ms);
        let state = session.state.as_mut().unwrap();
        init::<true>(&hand, exact_core_eval::lower, state, &BTreeMap::new()).unwrap();
        let s = &state.timers[0];
        assert!(s.armed);
        assert_eq!(s.next_ms, state.now_ms + f64::from(ms));
        println!(
            "CLOCK init 22 {ms} {} {} {} {}",
            row_interval(row).to_bits(),
            u8::from(s.armed),
            s.next_ms.to_bits(),
            u8::from(s.current_key.is_some())
        );
    }
    for flags in 0..32u32 {
        let row = &mut plan.timers[0];
        row.frame = flags & 1 != 0;
        row.once = flags & 2 != 0;
        row.change = flags & 4 != 0;
        row.gated = flags & 8 != 0;
        row.keyed = flags & 16 != 0;
        row.interval_ms = if row.frame || row.change { 0 } else { 100 };
        let ms = row.interval_ms;
        let interval = row_interval(row);
        let state = session.state.as_mut().unwrap();
        init::<true>(&plan, exact_core_eval::lower, state, &BTreeMap::new()).unwrap();
        let s = &state.timers[0];
        println!(
            "CLOCK init {flags} {ms} {} {} {} {}",
            interval.to_bits(),
            u8::from(s.armed),
            s.next_ms.to_bits(),
            u8::from(s.current_key.is_some())
        );
        for armed in [false, true] {
            for rearmed in [false, true] {
                let mut slot = s.clone();
                slot.armed = armed;
                slot.rearmed_live = rearmed;
                slot.next_ms = 42.;
                reschedule_live(&plan.timers[0], &mut slot, 1000., 1950., 2000.);
                println!(
                    "CLOCK reschedule {flags} {ms} {} {} {}",
                    u8::from(armed),
                    u8::from(rearmed),
                    slot.next_ms.to_bits()
                );
            }
        }
    }
    for (a, b, wa, wb, armed) in [
        (0., -0., 0, 4, true),
        (-0., 0., 4, 0, true),
        (1., 1., 0, 0, true),
        (1., 1., 4, 0, true),
        (1., 1., 0, 4, true),
        (1., 1., 4, 4, true),
        (2., 1., 0, 4, true),
        (0., 1., 0, 0, false),
        (f64::INFINITY, f64::NAN, 0, 0, true),
        (3., 4., 3, 0, true),
    ] {
        let mut slots = [initial.clone(), initial.clone()];
        slots[0].next_ms = a;
        slots[1].next_ms = b;
        slots[0].armed = armed;
        plan.timers[0].wait = wa;
        plan.timers[1].wait = wb;
        let index = due(&slots, &plan).map_or(u32::MAX, |(_, i)| i as u32);
        println!(
            "CLOCK due {} {} {wa} {wb} {} {index}",
            a.to_bits(),
            b.to_bits(),
            u8::from(armed)
        );
    }
    for (beat, delta, t) in [
        (1., 2., 0.),
        (1., 2., 1.),
        (1., 2., 3.),
        (1., 2., 3.1),
        (1000., 1000., 1950.),
        (0., FRAME_MS, 100.),
        (1000. + FRAME_MS, FRAME_MS, 1000. + 2.5 * FRAME_MS),
        (0., 0.1, 0.3),
        (0., 0.1, 1.7),
        (0., 0.1, 0.6),
    ] {
        let expected = beat_after(beat, delta, t);
        println!(
            "CLOCK beat {} {} {} {}",
            beat.to_bits(),
            delta.to_bits(),
            t.to_bits(),
            expected.to_bits()
        );
    }
    for (tag, bits, v) in [
        (2, (-0.0f64).to_bits(), Value::Number(-0.)),
        (2, 0, Value::Number(0.)),
        (2, 1, Value::Number(f64::from_bits(1))),
        (2, f64::INFINITY.to_bits(), Value::Number(f64::INFINITY)),
        (2, f64::NAN.to_bits(), Value::Number(f64::NAN)),
        (3, 0, Value::Bool(false)),
        (3, 1, Value::Bool(true)),
        (1, 0, Value::str("clé")),
        (4, 0, Value::Unit),
    ] {
        let key = TimerKey::from_value(&v);
        let payload = match key {
            Some(TimerKey::Num(n)) => n,
            Some(TimerKey::Bool(b)) => u64::from(b),
            _ => 0,
        };
        println!(
            "CLOCK key {tag} {bits} {} {payload}",
            u8::from(key.is_some())
        );
    }
}
