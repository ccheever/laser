use crate::k;
use exact_game_host::{AudioPull, MobileAudioStream, Refusal, PAUSE_OS_AUDIO};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const INITIAL_AUDIO_BACKOFF: Duration = Duration::from_millis(100);
pub const MAX_AUDIO_BACKOFF: Duration = Duration::from_millis(2000);
type StreamOpener = Box<
    dyn FnMut(Arc<dyn AudioPull>) -> Result<Option<Box<dyn MobileAudioStream>>, Refusal> + Send,
>;

pub struct MobileAudioController {
    pull: Arc<dyn AudioPull>,
    open: StreamOpener,
    stream: Option<Box<dyn MobileAudioStream>>,
    state: k::GaAudio,
    deadline: Option<Instant>,
}

impl MobileAudioController {
    pub fn new(
        pull: Arc<dyn AudioPull>,
        open: impl FnMut(Arc<dyn AudioPull>) -> Result<Option<Box<dyn MobileAudioStream>>, Refusal>
            + Send
            + 'static,
    ) -> Self {
        Self {
            pull,
            open: Box::new(open),
            stream: None,
            state: k::ga_audio(&Default::default(), 0, 0).unwrap(),
            deadline: None,
        }
    }

    fn perform(&mut self, op: u32, now: Option<Instant>) {
        self.state = k::ga_audio(&self.state, op, 0).unwrap();
        loop {
            let code = match self.state.request {
                0 => return,
                1 | 2 | 9 | 19 => {
                    self.pull.set_pause_bit(PAUSE_OS_AUDIO, true);
                    0
                }
                8 | 16 => {
                    self.pull.set_pause_bit(PAUSE_OS_AUDIO, false);
                    0
                }
                3 | 4 => self.stream.as_ref().unwrap().is_disconnected() as u32,
                5 => match (self.open)(self.pull.clone()) {
                    Ok(Some(stream)) => {
                        self.stream = Some(stream);
                        0
                    }
                    Err(_) => 1,
                    Ok(None) => 2,
                },
                6 | 12 | 13 | 18 => {
                    let _ = self.stream.take().unwrap().request_stop();
                    0
                }
                7 => self.stream.as_mut().unwrap().request_pause().is_err() as u32,
                10 => self
                    .pull
                    .configure(self.stream.as_ref().unwrap().sample_rate_hz())
                    .is_err() as u32,
                11 | 17 => self.stream.as_mut().unwrap().request_start().is_err() as u32,
                14 => (now.unwrap() < self.deadline.unwrap()) as u32,
                15 => {
                    self.deadline =
                        Some(now.unwrap() + Duration::from_millis(self.state.retry.into()));
                    0
                }
                _ => unreachable!(),
            };
            self.state = k::ga_audio(&self.state, 5, code).unwrap();
        }
    }
    pub fn set_foreground(&mut self, foreground: bool) {
        self.perform(1 + foreground as u32, None)
    }
    pub fn poll(&mut self) {
        self.poll_at(Instant::now())
    }
    pub fn poll_at(&mut self, now: Instant) {
        self.perform(3, Some(now))
    }
    pub fn next_retry_delay(&self) -> Option<Duration> {
        self.next_retry_delay_at(Instant::now())
    }
    pub fn next_retry_delay_at(&self, now: Instant) -> Option<Duration> {
        k::ga_delay(&self.state)
            .unwrap()
            .then(|| self.deadline.unwrap().saturating_duration_since(now))
    }
    pub fn stop(&mut self) {
        self.perform(4, None)
    }
    pub fn is_open(&self) -> bool {
        self.state.opened
    }
    pub fn is_started(&self) -> bool {
        self.state.started
    }
    pub fn is_foreground(&self) -> bool {
        self.state.foreground
    }
    pub fn sample_rate_hz(&self) -> u32 {
        self.stream.as_ref().map_or(0, |s| s.sample_rate_hz())
    }
    pub fn reconnects(&self) -> u64 {
        self.state.reconnects
    }
    pub fn open_failures(&self) -> u64 {
        self.state.failures
    }
}
impl Drop for MobileAudioController {
    fn drop(&mut self) {
        self.stop()
    }
}
