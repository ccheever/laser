#[test]
fn cp_clock_probe_timers() {
    use crate::{boot_linked, Constraints, DYNAMIC};
    let c = contract::compile(
        r#"component App
  state ticks = 0
  state active = true
  action tick
    ticks = ticks + 1
  task pulse when active
    every(100, tick)
  view
    text "probe"
"#,
    )
    .unwrap();
    let p = Plan::decode(&c.encode()).unwrap();
    println!(
        "PROBE arithmetic {:?} {:?} {:?}",
        virtual_frame(2., 6),
        row_interval(&p.timers[0]),
        beat_after(1., 2., 3.)
    );
    let mut session = match boot_linked::<true, { u32::MAX }>(
        &p,
        1,
        Constraints::new(320, 240),
        "/",
        0.,
        DYNAMIC,
    ) {
        Ok(session) => session,
        Err(err) => {
            println!("PROBE boot refused {err:?}");
            return;
        }
    };
    let s = session.state.as_ref().unwrap();
    println!("PROBE due {:?}", due(&s.timers, &p));
    if let Some(first) = s.timers.first().filter(|slot| slot.armed) {
        assert!(first.armed);
        step(&mut session, 0, false, 100.).unwrap();
        println!(
            "PROBE stepped {:?}",
            session.state.as_ref().unwrap().timers[0].next_ms
        );
    }

    let s = session.state.as_mut().unwrap();
    if let Some(slot) = s.timers.first_mut() {
        reschedule_live(&p.timers[0], slot, 100., 320., 320.);
        println!("PROBE reschedule {:?}", slot.next_ms);
    }
    let empty = BTreeMap::new();
    let staged = BTreeMap::from([(1usize, Value::Bool(false))]);
    for changes in [&empty, &staged] {
        let mut image = Image::<true>::new(s, changes);
        let value = image.slot(SlotsId(1), 0);
        let clock = image.clock();
        println!("PROBE image {value:?} {clock:?} {:?}", image.reads());
    }
    s.pending_direct_slots
        .push((SlotsId(1), Value::Bool(false)));
    let mut image = Image::<true>::new(s, &empty);
    println!("PROBE pending {:?}", image.slot(SlotsId(1), 0));
    s.pending_direct_slots.clear();
    if !s.timers.is_empty() {
        let batch = gate_step::<true>(&p, s, &staged, None, s.now_ms).unwrap();
        drop(batch);
        println!("PROBE discard {:?}", due(&s.timers, &p));
    }
    s.run = Some(|_, _, _| {
        Err(Trap::Question {
            site: exact_core_eval::QuestionSite::Argument(usize::MAX),
            cause: Box::new(Trap::Reader {
                site: exact_core_eval::ReadSite::Resource(usize::MAX),
                cause: Box::new(Trap::Constraint("Ω\t\n\0\"😀")),
            }),
        })
    });
    let nested = init::<true>(&p, exact_core_eval::lower, s, &BTreeMap::new()).err();
    println!("PROBE nested error {nested:?}");
    s.run = None;
    let err = init::<true>(&p, exact_core_eval::lower, s, &BTreeMap::new()).err();
    println!("PROBE boot error {err:?}");
}
