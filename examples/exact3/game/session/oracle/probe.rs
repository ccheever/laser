// Extra private paths. Append only to the two temporary travel modules,
// after the unmodified Cargo tests. All lines are compared with stock Rust.
#[test]
fn session_audit_probe() {
    use crate::{Clock, Origin, Session};
    use exact_game_core::{data, Identity, Tick, ViewId};
    use exact_game_drift::{Args, Drift, SEED};

    let clock = Clock::live(60, 3);
    let mut sum = Sum::default();
    sum.product(1.25, 3.5);
    sum.add(-4.);
    println!(
        "AUDIT clock {} {} {:?}",
        clock.hz(),
        clock.presentation_phase(0.25),
        sum.leading()
    );

    let mut s: Session = Session::new(1, 0);
    let args = data::encode(&Args::default());
    s.make(|| Ok(Origin::of::<Drift>(Identity::default(), args, SEED, |_| {})))
        .unwrap();
    s.attach(ViewId(0), [16., 16.], 1.).unwrap();
    s.devices(exact_game_drift::bindings()).unwrap();
    println!(
        "AUDIT wants {} {}",
        s.wants_pointer(),
        s.wants_canvas_wheel()
    );
    let rules = s.rules().unwrap();
    rules.locked = true;
    rules.wants_wheel = true;
    rules.wants_wheel_travel = true;
    assert!(s.canvas_wheel([1., 0.], [-1., 0.]).is_err());
    s.canvas_wheel([0.5, -3.], [2., 0.5]).unwrap();
    s.wheel_scaled([0.25, 1.], [2., 0.5]).unwrap();
    s.wheel_pixels([0.5, 1.], 2.).unwrap();
    s.wheel_pixels([0.5, 1.], 4.).unwrap();
    let rules = s.rules().unwrap();
    let scroll = rules.scroll.as_mut().unwrap();
    println!("AUDIT axes {:?}", scroll.axis().map(f32::to_bits));
    rules.flush_travel::<true>(Tick(0));
    let scroll = rules.scroll.as_mut().unwrap();
    scroll.add([0.5, 5.], 4., true).unwrap();
    println!("AUDIT steps {:?}", scroll.flush());
}
