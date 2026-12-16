use exact_android_shell::{Batch, Lifecycle, StampedLifecycle};
use exact_game_android::Pump;
use std::io::Write;
pub fn answers() {
    let mut f = std::fs::File::create("dispatch.bin").unwrap();
    let mut seed = 758;
    for _ in 0..24 {
        let mut pump = Pump::<()>::new(33);
        for at in 0..12 {
            let code = super::random(&mut seed) % 8;
            let edge = [
                Lifecycle::Start,
                Lifecycle::Stop,
                Lifecycle::Thermal(1),
                Lifecycle::TrimMemory(5),
                Lifecycle::Destroy,
                Lifecycle::Pause,
                Lifecycle::Resume,
                Lifecycle::WindowFocus(true),
            ][code as usize];
            let out = pump
                .take(Batch {
                    window: None,
                    facts: None,
                    lifecycle: [StampedLifecycle {
                        edge,
                        at_ns: at,
                        input_ns: at,
                    }]
                    .into(),
                    lifecycle_overflow: 0,
                    inputs: Default::default(),
                })
                .unwrap();
            f.write_all(&[at as u8, code as u8, pump.waiting() as u8, out.ended as u8])
                .unwrap();
        }
    }
}
