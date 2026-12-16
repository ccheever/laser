use exact_android_shell::LaunchClock;
use exact_game_android::*;
use exact_game_host::Refusal;
use exact_game_mount::{Closure, Forecast, FrameHost, Output};
use exact_gpu_device::{Recorder, SurfaceId};
use std::io::Write;
include!(env!("GA_FRAME_HOST"));

pub fn answers() {
    let mut dst = std::fs::File::create("host.bin").unwrap();
    let mut host = frame_host(
        Clocks {
            monotonic: 17,
            boottime: 23,
        },
        LaunchClock::start(|| (1000, 0)),
    );
    for i in 0..105 {
        if i == 64 {
            host.take_outputs();
        }
        let count = host.outputs().count();
        let dropped = host.dropped_outputs();
        host.output(Output::FreshPresses);
        dst.write_all(&[
            count as u8,
            dropped as u8,
            host.dropped_outputs() as u8,
            host.format() as u8,
        ])
        .unwrap();
        host.envelope(b"frame", None).unwrap();
        dst.write_all(&host.saves().last_written().seq.to_le_bytes())
            .unwrap();
    }
}
