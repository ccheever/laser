// Challenge the return path after K has processed the real query.
// Compiled only in the oracle, never into the Cargo overlay.
#![allow(dead_code, unused_imports)]
use exact_game_core::Tick;
mod native { include!(env!("LOOKS_ABI")); }
mod gc {
    use super::native;
    pub fn gc_looks_restart_step(
        s: &mut [u64], op: u32, arg: u64, serial: u64, present: bool, separate: bool,
    ) -> Result<u32, native::LaserError> {
        let tag = native::gc_looks_restart_step(s, op, arg, serial, present, separate)?;
        if op == 3 && std::env::args().nth(1).as_deref() == Some("challenge") {
            s[15] = !serial;
            return Ok(1);
        }
        Ok(tag)
    }
}
mod observer;
use observer::{Event, Observer, Restart};
mod reference;
fn main() {
    let mut candidate = Observer::default();
    let mut original = reference::Observer::default();
    let challenge = std::env::args().nth(1).as_deref() == Some("challenge");
    let mut checks = 0;
    for (since, serial) in [(Some(4),4), (None,5), (Some(4),6), (Some(6),6)] {
        if serial == 5 {
            candidate.event(Event::Clear(5));
            original.event(Event::Clear(5));
        }
        if since == Some(4) && serial == 6 {
            candidate.event(Event::Restored(Tick(30)));
            original.event(Event::Restored(Tick(30)));
        }
        let rust = original.since(since, serial);
        let expected = if challenge { Some(Restart::Restore(Tick(!serial))) } else { rust };
        let observed = candidate.since(since, serial);
        assert_eq!(observed, expected, "Observer::since ignored the binding result");
        checks += 1;
    }
    println!("{checks}");
}
