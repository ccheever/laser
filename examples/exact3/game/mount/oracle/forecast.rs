use exact_game_host::WallTime;
use exact_game_mount::{Forecast, FrameExecutor, NoticeWake, Wait};
use std::{cell::Cell, rc::Rc};

fn sample(
    period: u64,
    hz: u32,
    start: u64,
    bound: u64,
    deadline: Option<u64>,
    ask: bool,
    wake: bool,
) {
    let now = Rc::new(Cell::new(start));
    let clock = now.clone();
    let park = now.clone();
    let mut f = Forecast::with_clock(
        period.try_into().unwrap(),
        WallTime(start),
        move || clock.get(),
        move |d| {
            let t = d.unwrap().as_nanos() as u64;
            park.set(park.get() + t);
        },
    );
    if hz != 0 {
        f.cap(hz.try_into().unwrap());
    }
    f.updates(ask).unwrap();
    let w = NoticeWake::default();
    w.bind();
    let armed = w.arm();
    if wake {
        w.signal();
    }
    let (tag, target, step) = match f.wait(&armed, deadline, bound).unwrap() {
        Wait::Wake => (2, 0, 0),
        Wait::Deadline => (3, 0, 0),
        Wait::Update { target, period, .. } => (4, target, period),
        Wait::Rest => (5, 0, 0),
    };
    println!(
        "{period} {hz} {start} {bound} {} {ask} {} {wake} {} {tag} {target} {step} {}",
        deadline.unwrap_or(0),
        deadline.is_some(),
        now.get(),
        f.wall_time().0
    );
}
fn main() {
    // forecast.rs command-only deadline and drive.rs first forecast frame.
    sample(1_000_000, 0, 0, 0, Some(0), false, false);
    sample(1_000_000, 0, 0, 1_000_000_000, None, true, false);
    sample(4, 0, 2, 4, Some(6), true, false);
    sample(4, 0, 2, 3, None, true, false);
    sample(4, 0, 2, 4, None, true, false);
    sample(4, 0, 2, 4, Some(2), true, true);
    sample(4, 0, u64::MAX - 1, 4, None, true, false);
    let mut seed = 13u64;
    for i in 1..=48 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        sample(
            seed % 1000 + 1,
            i * 101,
            seed / 2,
            seed % 900000,
            (i % 3 != 0).then_some(seed / 2 + seed % 500000),
            i % 3 != 1,
            i % 7 == 0,
        );
    }
}
