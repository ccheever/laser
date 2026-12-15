//! A forecast sleeps to its estimated target. It has no source of shown times.
use super::*;
use crate::ffi::*;
use exact_gpu_device::{Capabilities, Recorder};
use std::num::{NonZeroU32, NonZeroU64};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub(crate) fn nanos(duration: Duration, negative: bool, wall: bool) -> Option<u64> {
    let mut value = [0];
    gm_nanos(
        duration.as_secs(),
        duration.subsec_nanos(),
        negative,
        wall,
        &mut value,
    )
    .unwrap()
    .then_some(value[0])
}

/// A portable clock for first readings, and a complete recording host for tests.
pub struct Forecast {
    elapsed: Box<dyn Fn() -> u64>,
    park: Box<dyn Fn(Option<Duration>)>,
    asking: bool,
    epoch: WallTime,
    interval: NonZeroU64,
    minimum: u64,
    pub last_picture: Option<Reading>,
    pub saved: Option<Vec<u8>>,
    pub aside: Option<Vec<u8>>,
    pub last_refusal: Option<Refusal>,
}
impl Forecast {
    pub fn new(period: NonZeroU64) -> Result<Self, Refusal> {
        let origin = Instant::now();
        let sample = SystemTime::now().duration_since(UNIX_EPOCH);
        let negative = sample.is_err();
        let epoch = nanos(sample.unwrap_or_default(), negative, true)
            .ok_or_else(|| Refusal("supply a wall clock in epoch nanoseconds".into()))?;
        Ok(Self::with_clock(
            period,
            WallTime(epoch),
            move || nanos(origin.elapsed(), false, false).unwrap(),
            |duration| match duration {
                Some(d) => thread::park_timeout(d),
                None => thread::park(),
            },
        ))
    }
    /// Use the supplied elapsed clock and interruptible park in the same time domain.
    pub fn with_clock(
        period: NonZeroU64,
        epoch: WallTime,
        elapsed: impl Fn() -> u64 + 'static,
        park: impl Fn(Option<Duration>) + 'static,
    ) -> Self {
        Self {
            epoch,
            elapsed: Box::new(elapsed),
            park: Box::new(park),
            asking: false,
            interval: period,
            minimum: 0,
            last_picture: None,
            saved: None,
            aside: None,
            last_refusal: None,
        }
    }
    pub fn target_kind(&self) -> TargetKind {
        match gm_forecast(13, 0).unwrap() {
            1 => TargetKind::Forecast,
            _ => TargetKind::Display,
        }
    }
    pub fn now(&self) -> HostTime {
        HostTime((self.elapsed)())
    }
    pub fn wall_time(&self) -> WallTime {
        WallTime(gm_wall(self.epoch.0, self.now().0).unwrap())
    }
    pub fn cap(&mut self, hz: NonZeroU32) {
        self.minimum = gm_cap(hz.get().into()).unwrap();
    }
}
impl FrameExecutor<Recorder> for Forecast {
    type Binding = ();
    fn wait(
        &mut self,
        wake: &NoticeWake,
        deadline: Option<u64>,
        bound_ns: u64,
    ) -> Result<Wait<()>, String> {
        let start = self.now().0;
        let mut words = [0; 2];
        loop {
            let interrupted = wake.interrupted();
            let now = if interrupted { start } else { self.now().0 };
            match gm_wait(
                self.interval.get(),
                self.minimum,
                start,
                now,
                bound_ns,
                deadline.unwrap_or(0),
                self.asking,
                deadline.is_some(),
                interrupted,
                &mut words,
            )
            .unwrap()
            {
                0 => (self.park)(None),
                1 => (self.park)(Some(Duration::from_nanos(words[0]))),
                2 => return Ok(Wait::Wake),
                3 => return Ok(Wait::Deadline),
                4 => {
                    return Ok(Wait::Update {
                        target: words[0],
                        period: words[1],
                        kind: self.target_kind(),
                        binding: (),
                    })
                }
                5 => return Ok(Wait::Rest),
                _ => unreachable!(),
            }
        }
    }
    fn updates(&mut self, enabled: bool) -> Result<(), String> {
        self.asking = gm_forecast(5, enabled as u64).unwrap() != 0;
        Ok(())
    }
    fn poll_by(&self, d: &Recorder) -> Option<u64> {
        (gm_forecast(0, d.has_replies() as u64).unwrap() != 0).then_some(0)
    }
    fn expires(&self, _: &Recorder, _: SubmissionId, began: u64) -> u64 {
        gm_forecast(1, began).unwrap()
    }
    fn register(&mut self, _: &mut Recorder, _: &[u8]) -> Result<(), String> {
        match gm_forecast(8, 0).unwrap() {
            1 => Err("supply a bundle-capable device for this world".into()),
            _ => unreachable!(),
        }
    }
    fn visible(&mut self, d: &mut Recorder, shown: bool) -> Result<(), String> {
        d.set_visible(gm_forecast(6, shown as u64).unwrap() != 0);
        Ok(())
    }
    fn rate(&mut self, _: &mut Recorder, _: SurfaceId, hz: NonZeroU32) -> Result<(), String> {
        self.cap(hz);
        Ok(())
    }
    fn end_generation(&mut self, device: &mut Recorder) -> Vec<Reply> {
        match gm_forecast(14, 0).unwrap() {
            1 => device.poll(),
            _ => unreachable!(),
        }
    }
    fn close_retained_generation(&mut self) -> Vec<Reply> {
        Vec::with_capacity(gm_forecast(9, 0).unwrap() as usize)
    }
    fn recover(&mut self, _: Option<Recorder>, generation: u32) -> Result<Recorder, String> {
        Ok(Recorder::new(
            gm_forecast(7, generation.into()).unwrap() as u32,
            Capabilities(0),
        ))
    }
}
impl FrameHost<Recorder> for Forecast {
    type Executor = Self;
    type Window = ();
    fn executor(&mut self) -> &mut Self {
        self
    }
    fn format(&self) -> Format {
        match gm_forecast(12, 0).unwrap() {
            0 => Format::Rgba8Unorm,
            _ => unreachable!(),
        }
    }
    fn monotonic(&self) -> HostTime {
        self.now()
    }
    fn wall(&self) -> WallTime {
        self.wall_time()
    }
    fn attach(&mut self, d: &mut Recorder, _: &(), _: [u32; 2]) -> Result<SurfaceId, Refusal> {
        let surface = SurfaceId(gm_forecast(4, 0).unwrap() as u32);
        d.attach(surface);
        Ok(surface)
    }
    fn resize(&mut self, _: &mut Recorder, _: [u32; 2]) -> Result<(), Refusal> {
        Ok(())
    }
    fn fits(&mut self, _: &mut Recorder, _: [u32; 2]) -> bool {
        gm_forecast(10, 0).unwrap() != 0
    }
    fn detach(&mut self, _: &mut Recorder) -> Result<Closure, Refusal> {
        Ok(match gm_forecast(11, 0).unwrap() {
            0 => Closure::Released,
            _ => Closure::DeviceLost,
        })
    }
    fn close_lost(&mut self, _: &mut Recorder) {}
    fn envelope(&mut self, b: &[u8], aside: Option<&Refusal>) -> Result<(), Refusal> {
        if gm_forecast(3, aside.is_some() as u64).unwrap() == 2 {
            let why = aside.unwrap();
            self.aside = Some(b.to_vec());
            self.last_refusal = Some(why.clone());
        } else {
            self.saved = Some(b.to_vec());
        }
        Ok(())
    }
    fn output(&mut self, v: Output) {
        let tag = match &v {
            Output::Reading(Reading::Picture { .. }) => 1,
            Output::Refused(_) => 2,
            _ => 3,
        };
        match (gm_forecast(2, tag).unwrap(), v) {
            (1, Output::Reading(r)) => self.last_picture = Some(r),
            (2, Output::Refused(r)) => self.last_refusal = Some(r),
            _ => {}
        }
    }
}
