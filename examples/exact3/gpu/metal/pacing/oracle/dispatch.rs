// The original job loop sees a real channel with one job followed by
// Stop. Replace SDK calls and time only. No physical display is needed.
struct Layer;
impl Layer {
    fn native(&self) -> &Self {
        self
    }
}
fn release_layer(_: &Layer, _: &Claim) {}
impl pacing_tests::Hold {
    fn between_runs(&self, _: pacing_tests::PacingSeed) {}
}
mod dispatch {
    use super::{Arc, Layer, Shared};
    use std::{cell::RefCell, sync::mpsc, time::Duration};
    include!("thread.rs");
    struct LinkControl(bool);
    impl LinkControl {
        fn send(&self, job: Job) -> Result<(), String> {
            if !self.0 {
                return Err("ended".into());
            }
            if let Job::Rate(_, reply) | Job::Latency(_, reply) = job {
                reply.send(Ok(())).unwrap();
            }
            Ok(())
        }
    }
    #[derive(Default)]
    struct Trace {
        operations: Vec<(u32, u64)>,
        reject: bool,
        time: Duration,
    }
    thread_local! {static TRACE:RefCell<Trace>=RefCell::default();}
    #[derive(Clone, Copy)]
    struct Instant(Duration);
    impl Instant {
        fn now() -> Self {
            Self(TRACE.with_borrow(|t| t.time))
        }
        fn saturating_duration_since(&self, now: Self) -> Duration {
            self.0.saturating_sub(now.0)
        }
    }
    impl std::ops::Add<Duration> for Instant {
        type Output = Self;
        fn add(self, d: Duration) -> Self {
            Self(self.0 + d)
        }
    }

    struct Started {
        run_loop: SendRunLoop,
        #[cfg(debug_assertions)]
        link: Option<()>,
    }
    struct SendRunLoop(());
    struct CFRunLoop;
    impl CFRunLoop {
        fn current() -> Option<()> {
            Some(())
        }
    }
    struct Active;
    fn schedule(_: &Layer, _: &Arc<Shared>, _: Scheduled) -> Result<Active, String> {
        Ok(Active)
    }
    struct CAMetalLayer;
    impl CAMetalLayer {
        fn new() -> Self {
            Self
        }
        #[allow(non_snake_case)]
        fn setMaximumDrawableCount(&self, _: u32) {
            unreachable!()
        }
    }
    fn record(op: u32, value: u64) {
        TRACE.with_borrow_mut(|t| t.operations.push((op, value)));
    }
    impl Active {
        fn set_paused(&self, paused: bool) {
            record(u32::from(!paused), 0)
        }
        fn set_rate(&self, rate: Option<f32>) {
            record(2, rate.map_or(u64::MAX, |r| u64::from(r.to_bits())))
        }
        fn set_latency(&self, latency: f32) -> Result<(), String> {
            record(3, latency.to_bits().into());
            Ok(())
        }
        fn invalidate(&self) {
            record(7, 0)
        }
        fn weak_metal(&self) -> Option<()> {
            None
        }
    }
    fn run_once(_: &Shared, seconds: f64) {
        let duration = Duration::from_secs_f64(seconds);
        record(6, duration.as_nanos() as u64);
        TRACE.with_borrow_mut(|t| t.time += duration);
    }
    fn native<T>(name: &str, f: impl FnOnce() -> T) -> Result<T, String> {
        let value = f();
        if name != "pacing thread run loop" && TRACE.with_borrow(|t| t.reject) {
            Err(name.into())
        } else {
            Ok(value)
        }
    }
    #[cfg(generated)]
    mod scheduled {include!("scheduled.rs");}
    #[cfg(generated)]
    pub fn original_config(rate:Option<f32>,latency:Option<f32>,use_ca_link:bool,paused:bool) -> (u32,u32,u32,u32,u32,u32) {
        scheduled::observe(LinkConfig{rate,latency,use_ca_link,paused})
    }
    pub fn run() {
        for mask in 0..16 {
            let ca=mask&1!=0;
            let paused=mask&2!=0;
            let rate=(mask&4!=0).then_some(-0.0);
            let latency=(mask&8!=0).then_some(1.5);
            let c=unpack(plan(LinkConfig {rate,latency,use_ca_link:ca,paused}));
            let a=c.rate.map_or(0,f32::to_bits);
            let b=if c.use_ca_link {0} else {c.latency.map_or(0,f32::to_bits)};
            println!("gm_test_plan(rate: {},latency: {},ca: {ca},paused: {paused},a: {a},b: {b},target: {},suspended: {})",rate.is_some(),latency.is_some(),c.use_ca_link,c.paused);
        }
        for sent in [false, true] {
            let control = LinkControl(sent);
            for (kind, r) in [
                control.pause(),
                control.resume(),
                control.retarget(None),
                control.set_latency(1.25),
                {
                    control.stop();
                    Ok(())
                },
            ]
            .into_iter()
            .enumerate()
            {
                let answer = if r.is_err() {
                    1u64
                } else if kind == 2 || kind == 3 {
                    Duration::from_secs(1).as_nanos() as u64
                } else {
                    0
                };
                println!("gm_pacing_control(kind: {kind}, sent: {sent})=={answer}");
            }
        }
        for kind in 0..=4 {
            for mask in 0..8 {
                let updated = mask & 1 != 0;
                let reject = mask & 2 != 0;
                let present = mask & 4 != 0;
                let shared = Arc::new(Shared::default());
                if updated {
                    shared.begin_update();
                }
                TRACE.with_borrow_mut(|t| {
                    *t = Trace {
                        reject,
                        ..Trace::default()
                    }
                });
                let (start, receive) = mpsc::sync_channel(1);
                let (send, take) = mpsc::channel();
                let (reply, answer) = mpsc::sync_channel(1);
                let job = match kind {
                    0 => Job::Pause,
                    1 => Job::Resume,
                    2 => Job::Rate(present.then_some(30.0), reply),
                    3 => Job::Latency(1.5, reply),
                    _ => Job::Stop,
                };
                send.send(wire(job)).unwrap();
                send.send(wire(Job::Stop)).unwrap();
                pacing_thread(Layer, shared.clone(), plan(LinkConfig {rate:None, latency:None, use_ca_link:false, paused:false}), take, start);
                assert!(receive.recv().unwrap().is_ok());
                let s = shared.slot();
                let outcome = if s.detached.as_ref().unwrap().is_ok() {
                    5
                } else {
                    6
                };
                let action = if let Ok(r) = answer.try_recv() {
                    assert_eq!(r.is_err(), reject);
                    2
                } else if s.fault.is_some() {
                    1
                } else {
                    0
                };
                let mut log = TRACE.with_borrow_mut(|t| std::mem::take(&mut t.operations));
                assert_eq!(log.pop(), Some((7, 0)));
                let grace = if log.last().is_some_and(|p| p.0 == 6) {
                    log.pop().unwrap().1
                } else {
                    0
                };
                let (op, value) = log.pop().unwrap_or((4, 0));
                assert!(log.is_empty());
                println!(
                    "gm_test_job(kind: {kind}, updated: {updated}, reject: {reject}, present: {present}, op: {op}, value: {value}, action: {action}, grace: {grace}, outcome: {outcome})"
                );
            }
        }
    }
}
