// Take the pause branch verbatim from the original Sim method.
#[allow(dead_code, unused_imports)]
mod k { include!("abi/history.rs"); }
struct Sim { pause_backlog: Option<u64>, paused: bool }
impl Sim {
    fn is_paused(&self) -> bool { self.paused }
    // ORIGINAL
}
fn main() {

    let checked = std::env::args().nth(1).unwrap() == "yes";
    let mut count = 0;
    for paused in [false, true] {
        for n in [0, 1, 2, u64::MAX] {
            for b in [0, 1, u64::MAX] {
                let mut sim = Sim { pause_backlog: Some(b), paused };
                let hook = std::panic::take_hook();
                std::panic::set_hook(Box::new(|_| {}));
                let expected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                    || sim.unpaused_steps(n)));
                let charge = std::panic::catch_unwind(|| n + b);
                let tick = std::panic::catch_unwind(|| b + 1);
                std::panic::set_hook(hook);
                let c = k::gc_history_charge_mode(n, b, u64::MAX, checked).unwrap();
                assert_eq!(c.status == 6, charge.is_err());
                if let Ok(v) = charge { assert_eq!(c.value, v); }
                let t = k::gc_history_publish_mode(b, 5, paused, checked).unwrap();
                assert_eq!(t.full, tick.is_err());
                if let Ok(v) = tick { assert_eq!(t.next, v); }
                let r = k::gc_history_steps_mode(n, paused, cfg!(debug_assertions), b, checked).unwrap();
                assert_eq!(r.full, expected.is_err());
                if let Ok(steps) = expected { assert_eq!(steps, r.steps); }
                if cfg!(debug_assertions) {
                    assert_eq!(Some(r.deferred), sim.pause_backlog, "paused {paused}, n {n}, b {b}");
                }
                count += 1;
            }
        }
    }
    println!("{count}");
}
