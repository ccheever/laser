// Same typed view, sample stream and observer for both owners.
use exact_game_host::{Level, RenderScale};
use exact_game_hosted::{FrameTimingLog, FrameTimingSample};
use std::{collections::VecDeque, hint::black_box, mem::size_of, time::Instant};
#[link(name = "hosted", kind = "static")]
unsafe extern "C" {}
mod k {
    include!(env!("HW_ABI"));
}
fn sample(i: u64) -> FrameTimingSample {
    FrameTimingSample {
        frame_index: i,
        frame_ns: 16_666_667,
        ticks_run: 1,
        present_skipped: i % 7 == 0,
        render_scale: RenderScale::Medium,
        memory_pressure: Level::Fair,
        thermal_pressure: Level::Serious,
    }
}
fn main() {
    let n = 200_000;
    for r in 0..13 {
        let mut rust = FrameTimingLog::default();
        let mut view = VecDeque::new();
        let mut log = [0u64; 3];
        let mut ns = [0u128; 2];
        for j in 0..2 {
            let arm = (j + r) % 2;
            let t = Instant::now();
            if arm == 0 {
                for i in 0..n {
                    rust.push(black_box(sample(i)));
                }
            } else {
                for i in 0..n {
                    let s = black_box(sample(i));
                    if k::hw_timing(&mut log, false).unwrap() == 1 {
                        view.pop_front();
                    }
                    view.push_back(s);
                }
            }
            ns[arm] = t.elapsed().as_nanos();
        }
        assert_eq!(rust.samples(), &view);
        assert_eq!(
            log,
            [rust.len() as u64, rust.total_recorded(), rust.dropped()]
        );
        let slot = size_of::<FrameTimingSample>();
        println!(
            "{r} {n} {} {} {} {}",
            ns[0],
            ns[1],
            size_of::<FrameTimingLog>() + rust.samples().capacity() * slot,
            size_of::<VecDeque<FrameTimingSample>>()
                + size_of::<[u64; 3]>()
                + view.capacity() * slot
        );
    }
}
