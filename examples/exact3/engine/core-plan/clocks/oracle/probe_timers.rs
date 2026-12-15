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
    let mut session =
        boot_linked::<true, { u32::MAX }>(&p, 1, Constraints::new(320, 240), "/", 0., DYNAMIC)
            .unwrap();
    let s = session.state.as_ref().unwrap();
    println!("PROBE due {:?}", due(&s.timers, &p));
    if let Some(first) = s.timers.first().filter(|slot| slot.armed) {
        let mut slot = first.clone();
        reschedule_live(&p.timers[0], &mut slot, 100., 320., 320.);
        println!("PROBE reschedule {:?}", slot.next_ms);
        step(&mut session, 0, false, 100.).unwrap();
        println!(
            "PROBE stepped {:?}",
            session.state.as_ref().unwrap().timers[0].next_ms
        );
    }
}
