// Both copies of history.rs are compiled with the same independent -C flags.
// A caught overflow must leave the history and its next operation unchanged.
macro_rules! run {
    ($fx:ident, $arm:expr) => {{
        use exact_game_core::math::Pose;
        use $fx::{Tick, TrailEffect, TrailPoints};
        let mut results = Vec::new();
        for tick in [0, 7, u64::MAX] {
            let mut effect = TrailEffect::points(2);
            effect.style.life = f32::INFINITY;
            let mut h = TrailPoints::with_depth(effect, 0);
            assert_eq!(h.deadline(), None);
            assert!(h.sample(Tick(tick), Pose::IDENTITY, true));
            let before = h.payload();
            $arm;
            let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.deadline()))
                .map_err(|error| {
                    let msg = error
                        .downcast_ref::<&str>()
                        .copied()
                        .or_else(|| error.downcast_ref::<String>().map(String::as_str));
                    assert_eq!(msg, Some("attempt to add with overflow"));
                });
            assert_eq!(before, h.payload());
            results.push((
                answer,
                h.sample(Tick(tick), Pose::IDENTITY, true),
                h.payload(),
            ));
        }
        results
    }};
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let want = run!(fx_reference, ());
    let wrapped = want.iter().all(|(deadline, _, _)| deadline.is_ok());
    let index = std::env::args().nth(1).unwrap().parse().unwrap();
    fx_candidate::watch(index, false);
    assert_eq!(want, run!(fx_candidate, fx_candidate::arm()));
    let hits = fx_candidate::disarm();
    if wrapped {
        assert_eq!(hits, want.len());
        fx_candidate::watch(index, true);
        assert_ne!(want, run!(fx_candidate, fx_candidate::arm()));
        assert_eq!(hits, fx_candidate::disarm());
    } else {
        assert_eq!(hits, 0);
        assert!(want.iter().all(|(deadline, _, _)| deadline.is_err()));
    }
    println!("{} {}", if wrapped { "wrap" } else { "panic" }, want.len());
}
