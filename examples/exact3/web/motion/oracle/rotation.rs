// Same pointer samples for platform Rust, libm-linked Rust and the K adapter.
use exact_motion::gesture::{GestureProgram, PointerPhase, PointerSample};
use web::{codec, Motion};
fn main() {
    let mut m = Motion::new();
    m.observe(7, [0., 0., 0., 0., 1., 0., 1.], None, 0.)
        .unwrap();
    m.register_gesture_program(GestureProgram::photo_transform(7, [10., 20.], 0.5, 4.))
        .unwrap();
    let mut count = 0;
    let mut step = |id, phase, x, y, t| {
        let events = m
            .gesture_pointer(PointerSample::new(id, phase, x, y, t), &[7])
            .unwrap();
        let mut out = Vec::new();
        codec::encode_program_events(&events, &mut out);
        count += usize::from(!out.is_empty());
        for v in out {
            let word = if v.is_nan() {
                f64::NAN.to_bits()
            } else {
                v.to_bits()
            };
            print!("{word:016x} ");
        }
        println!();
    };
    step(1, PointerPhase::Down, 40., 20., 0.);
    step(2, PointerPhase::Down, 80., 20., 0.01);
    for i in 1..=2000 {
        let (s, c) = libm::sincos(i as f64 * 0.37123456789);
        step(
            2,
            PointerPhase::Move,
            40. + 40. * c,
            20. + 40. * s,
            0.01 + i as f64 / 120.,
        );
    }
    assert!(count >= 1999, "only {count} eventful calls");
}
