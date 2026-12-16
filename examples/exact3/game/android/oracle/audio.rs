use exact_game_android::MobileAudioController;
use exact_game_host::{AudioPull, MobileAudioStream, Refusal};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Log(Mutex<(u8, u64)>);
impl Log {
    fn add(&self, op: u64) -> u8 {
        let mut s = self.0.lock().unwrap();
        s.1 = s.1 * 10 + op;
        s.0
    }
    pub(super) fn begin(&self, flags: u8) {
        *self.0.lock().unwrap() = (flags, 0);
    }
}
fn result(bad: bool) -> Result<(), Refusal> {
    if bad {
        Err(Refusal("injected".into()))
    } else {
        Ok(())
    }
}
impl AudioPull for Log {
    fn configure(&self, _: u32) -> Result<(), Refusal> {
        result(self.add(2) & 4 != 0)
    }
    fn active_sample_rate(&self) -> u32 {
        48000
    }
    fn set_pause_bit(&self, _: u32, v: bool) {
        self.add(if v { 3 } else { 4 });
    }
    fn pause_bits(&self) -> u32 {
        0
    }
    fn render_interleaved_realtime(&self, _: &mut [f32], _: u32) -> u32 {
        unreachable!()
    }
    fn render_planar_realtime(&self, _: &mut [f32], _: &mut [f32], _: u32) -> u32 {
        unreachable!()
    }
}
pub(super) struct Stream(pub(super) Arc<Log>);
impl MobileAudioStream for Stream {
    fn sample_rate_hz(&self) -> u32 {
        48000
    }
    fn request_start(&mut self) -> Result<(), Refusal> {
        result(self.0.add(5) & 8 != 0)
    }
    fn request_pause(&mut self) -> Result<(), Refusal> {
        result(self.0.add(6) & 32 != 0)
    }
    fn request_stop(&mut self) -> Result<(), Refusal> {
        result(self.0.add(7) & 32 != 0)
    }
    fn is_disconnected(&self) -> bool {
        self.0.add(8) & 16 != 0
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        self.0.add(9);
    }
}

pub fn answers() {
    let mut dst = std::fs::File::create("audio.bin").unwrap();
    // Event, time in milliseconds, injected faults. Includes the traces in mobile_audio.rs.
    let mut traces = vec![
        vec![
            (3, 0, 0),
            (2, 0, 0),
            (3, 0, 0),
            (1, 0, 0),
            (2, 0, 0),
            (3, 20, 16),
            (1, 20, 0),
            (3, 40, 16),
        ],
        vec![
            (2, 0, 0),
            (3, 0, 1),
            (3, 50, 0),
            (3, 99, 0),
            (3, 100, 4),
            (3, 300, 8),
            (3, 700, 0),
        ],
        vec![
            (2, 0, 0),
            (3, 0, 2),
            (3, 1000, 0),
            (3, 2000, 0),
            (1, 2000, 0),
            (2, 2000, 0),
            (3, 3000, 0),
        ],
        vec![(2, 0, 0), (3, 0, 0), (3, 20, 16)],
        vec![
            (2, 0, 0),
            (3, 0, 0),
            (1, 1, 32),
            (2, 2, 8),
            (3, 2, 0),
            (1, 3, 0),
            (2, 4, 16),
            (3, 4, 17),
            (1, 4, 0),
            (2, 5, 0),
            (3, 104, 0),
        ],
        vec![
            (2, 0, 0),
            (3, 0, 1),
            (3, 100, 1),
            (3, 300, 1),
            (3, 700, 1),
            (3, 1500, 1),
            (3, 3100, 1),
            (3, 5099, 0),
            (3, 5100, 1),
            (3, 7101, 0),
        ],
    ];
    let mut seed = 3362;
    for _ in 0..8 {
        let mut trace = vec![];
        for t in 0..40 {
            let op = match super::random(&mut seed) % 7 {
                0 => 1,
                1 | 2 => 2,
                _ => 3,
            };
            trace.push((op, t * 113, (super::random(&mut seed) >> 26) as u8));
        }
        traces.push(trace);
    }
    for trace in traces {
        let log = Arc::new(Log::default());
        let open = log.clone();
        let mut ctrl = MobileAudioController::new(log.clone(), move |_| match open.add(1) & 3 {
            1 => Err(Refusal("open".into())),
            2 => Ok(None),
            _ => Ok(Some(Box::new(Stream(open.clone())))),
        });
        let start = Instant::now();
        for (op, t, fault) in [(0, 0, 0)].into_iter().chain(trace).chain([
            (4, 9999, 0),
            (2, 9999, 0),
            (3, 9999, 0),
            (4, 9999, 0),
        ]) {
            log.begin(fault);
            let now = start + Duration::from_millis(t);
            match op {
                1 | 2 => ctrl.set_foreground(op == 2),
                3 => ctrl.poll_at(now),
                4 => ctrl.stop(),
                _ => {}
            }
            let delay = ctrl
                .next_retry_delay_at(now)
                .map_or(u32::MAX, |d| d.as_millis() as u32);
            dst.write_all(&[
                op,
                fault,
                ctrl.is_foreground() as u8,
                ctrl.is_open() as u8,
                ctrl.is_started() as u8,
                ctrl.open_failures() as u8,
                ctrl.reconnects() as u8,
            ])
            .unwrap();
            dst.write_all(&(t as u32).to_le_bytes()).unwrap();
            dst.write_all(&delay.to_le_bytes()).unwrap();
            dst.write_all(&log.0.lock().unwrap().1.to_le_bytes())
                .unwrap();
        }
    }
}
