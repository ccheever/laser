mod publications;
mod hints;
mod tracks;
mod limits;
mod names;
use exact_game_core::Tick;
#[path="restarts.rs"]
mod restarts;
use restarts::{Event, Observer, Restart};

fn main() {
    let mut seed = 3861u64;
    for run in 0..8 {
        let mut observer = Observer::default();
        for serial in 1..=16 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let op = match (run,serial) {
                (0, 1..=5) => 2,
                (1, 2|3) => 1,
                (1, 4) => 2,
                _ => seed >> 62,
            };
            let tick = if serial==1 { u64::MAX } else { seed % 37 };
            if op==0 {
                observer.event(Event::Begin(serial));
            } else {
                observer.event(Event::Clear(serial));
                if op>=2 { observer.event(Event::Restored(Tick(tick))); }
            }
            if run==0 && serial<5 {
                println!("{run} {serial} {op} {tick} -2 0 0");
                continue;
            }
            for since in [None, Some(serial), Some(serial-1), Some(serial.saturating_sub(3))] {
                let (tag,t) = match observer.since(since, serial) {
                    None => (0,0),
                    Some(Restart::Restore(t)) => (1,t.0),
                    Some(Restart::AnotherHistory) => (2,0),
                };
                println!("{run} {serial} {op} {tick} {} {tag} {t}",since.map_or(-1,|v| v as i64));
            }
        }
    }
    names::record();
    limits::record();
    hints::record();
    tracks::record();
    publications::record();
    tracks::boundary();
    tracks::fields();
}
