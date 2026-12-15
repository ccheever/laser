use exact_game_host::WallTime;
use exact_game_mount::{Forecast, FrameExecutor, NoticeWake, Wait};
use std::{cell::Cell, hint::black_box, rc::Rc, time::Instant};
include!("abi/api.rs");
fn main() {
    let clock = Rc::new(Cell::new(0));
    let c = clock.clone();
    let mut f = Forecast::with_clock(
        7.try_into().unwrap(),
        WallTime(0),
        move || c.get(),
        |_| unreachable!(),
    );
    let w = NoticeWake::default();
    w.bind();
    let w = w.arm();
    f.updates(true).unwrap();
    let mut words = [0; 2];
    println!("forecast_due 200000 waits per sample, ns, Rust object {} B, K interval/minimum/asking + result words {} B",std::mem::size_of_val(&f),std::mem::size_of::<(u64,u64,bool)>()+std::mem::size_of_val(&words));
    for i in 0..9 {
        let mut times = [0; 2];
        for arm in [i % 2, 1 - i % 2] {
            let start = Instant::now();
            for tick in 0..200000u64 {
                let now = black_box(tick);
                clock.set(now);
                let due = black_box(now);
                let ok = if arm == 0 {
                    matches!(f.wait(&w, Some(due), 7).unwrap(), Wait::Deadline)
                } else {
                    ffi::gm_wait(
                        7,
                        0,
                        clock.get(),
                        clock.get(),
                        7,
                        due,
                        true,
                        true,
                        w.interrupted(),
                        &mut words,
                    )
                    .unwrap()
                        == 3
                };
                assert!(black_box(ok));
            }
            times[arm] = start.elapsed().as_nanos();
        }
        println!("pair {i} rust {} k {}", times[0], times[1]);
    }
}
