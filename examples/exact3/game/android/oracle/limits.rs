// The public constructor always starts both counters at zero. Compile the
// original module here so this fixture can set its private starting state.
#![allow(dead_code)]
#[cfg(not(ga_mixed))]
include!(env!("GA_AUDIO"));
#[cfg(ga_mixed)]
include!("adapter/audio.rs");

pub fn record() {
    use super::audio::{Log, Stream};
    use std::io::Write;
    let mut dst = std::fs::OpenOptions::new()
        .append(true)
        .open("audio.bin")
        .unwrap();
    for delta in [2u8, 1, 0] {
        let log = Arc::new(Log::default());
        let mut ctrl = MobileAudioController::new(log.clone(), |_| Err(Refusal("open".into())));
        ctrl.stream = Some(Box::new(Stream(log.clone())));
        ctrl.foreground_for_test(u64::MAX - u64::from(delta));
        log.begin(16);
        let now = Instant::now();
        ctrl.poll_at(now);
        dst.write_all(&[6, delta, 0]).unwrap();
        dst.write_all(&ctrl.reconnects().to_le_bytes()).unwrap();
        dst.write_all(&ctrl.open_failures().to_le_bytes()).unwrap();
        let ms = ctrl.next_retry_delay_at(now).unwrap().as_millis() as u32;
        dst.write_all(&ms.to_le_bytes()).unwrap();
    }
}

impl MobileAudioController {
    fn foreground_for_test(&mut self, seed: u64) {
        #[cfg(not(ga_mixed))]
        {
            self.foreground = true;
            self.started = true;
            self.reconnects = seed;
            self.open_failures = seed;
        }
        #[cfg(ga_mixed)]
        {
            self.state.foreground = true;
            self.state.started = true;
            self.state.opened = true;
            self.state.reconnects = seed;
            self.state.failures = seed;
        }
    }
}
