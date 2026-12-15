use exact_game_host::{Level, RenderScale};
use exact_game_hosted::{FrameTimingLog, FrameTimingSample, MAX_TIMING_SAMPLES};
fn sample(i: u64) -> FrameTimingSample {
    FrameTimingSample {
        frame_index: i,
        frame_ns: 16_666_667,
        ticks_run: 1,
        present_skipped: false,
        render_scale: RenderScale::Medium,
        memory_pressure: Level::Fair,
        thermal_pressure: Level::Serious,
    }
}
fn main() {
    let mut log = FrameTimingLog::default();
    let mut seed = 731u32;
    for n in [0, 1, MAX_TIMING_SAMPLES - 2, 1, 1, 24, 0, 8, 1025]
        .into_iter()
        .chain((0..16).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed % 300) as usize
        }))
    {
        if n == 0 {
            log.clear();
        }
        for _ in 0..n {
            log.push(sample(log.total_recorded()));
        }
        println!(
            "ring {n} {} {} {}",
            log.len(),
            log.total_recorded(),
            log.dropped()
        );
    }
}
