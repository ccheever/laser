#![allow(dead_code, unused_imports)]
use std::{
    cell::{Cell, RefCell},
    num::NonZeroU32,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
include!("original.rs");
mod k {
    include!("abi/gm_executor.rs");
}
type SurfaceId = u32;
type SubmissionId = u32;
enum Pacing {
    DisplayLink,
}
struct MetalDevice(bool);
impl MetalDevice {
    fn metal_pacing(&self, _: u32) -> Option<Pacing> {
        None
    }
    fn set_metal_frame_rate(&mut self, _: u32, _: Option<f32>) -> Result<(), String> {
        Ok(())
    }
    fn has_pending_presentation(&self, _: u32) -> bool {
        self.0
    }
}
thread_local! {
 static NOW:Cell<u64>=Cell::new(0);static FIRST:Cell<bool>=Cell::new(false);
 static INTERRUPT:Cell<bool>=Cell::new(false);static STEP:Cell<u32>=Cell::new(0);static PARK:Cell<u64>=Cell::new(0);
}
mod ffi {
    use super::*;
    pub fn host_time_ns() -> u64 {
        if FIRST.replace(false) { 10 } else { NOW.get() }
    }
}
mod thread {
    use super::*;
    pub fn park_timeout(t: Duration) {
        PARK.set(t.as_nanos() as u64);
        STEP.set(3)
    }
    pub fn park() {
        STEP.set(4)
    }
}
struct NoticeWake;
impl NoticeWake {
    fn interrupted(&self) -> bool {
        STEP.get() != 0 || (!FIRST.get() && INTERRUPT.get())
    }
    fn frame_thread(&self) -> std::thread::Thread {
        std::thread::current()
    }
}
struct Update {
    target_presentation: f64,
    target: f64,
}
struct Pending {
    update: Update,
}
struct Slot {
    frame_thread: Option<std::thread::Thread>,
    idle: u32,
    paused: bool,
    fault: Option<String>,
    pending: Option<Pending>,
    last_update_ns: u64,
    last_resumed_ns: u64,
    awaiting_resize: bool,
}
struct Shared(RefCell<Slot>, bool);
impl Shared {
    fn slot(&self) -> std::cell::RefMut<'_, Slot> {
        let mut s = self.0.borrow_mut();
        s.paused = self.1 && s.frame_thread.is_some();
        s
    }
}
struct Source {
    shared: Shared,
    executor_pending: Arc<Mutex<Option<Pending>>>,
}
fn resume_source(_: &Source, _: u64) -> Result<(), String> {
    STEP.set(8);
    Ok(())
}
struct MetalFrameBinding {
    pending: Option<Arc<Mutex<Option<Pending>>>>,
    live: Arc<AtomicBool>,
}
enum TargetKind {
    Forecast,
    Display,
}
enum Wait<B> {
    Wake,
    Deadline,
    Rest,
    Update {
        target: u64,
        period: u64,
        kind: TargetKind,
        binding: B,
    },
}
trait FrameExecutor<D> {
    type Binding;
    fn wait(
        &mut self,
        wake: &NoticeWake,
        d: Option<u64>,
        b: u64,
    ) -> Result<Wait<Self::Binding>, String>;
    fn expires(&self, d: &D, id: SubmissionId, began: u64) -> u64;
    fn rate(&mut self, d: &mut D, s: SurfaceId, hz: NonZeroU32) -> Result<(), String>;
}
#[derive(Default)]
struct Executor {
    binding_live: Arc<AtomicBool>,
    updates_enabled: bool,
    source: Option<Source>,
    min_period_ns: u64,
    forecast_target: Option<u64>,
    last_target_ns: Option<u64>,
    requested_rate: Option<f32>,
}
impl Executor {
    fn take_error(&self) -> Result<(), String> {
        Ok(())
    }
}
fn main() {
    if std::env::args().nth(1).is_some() {
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut count = 0;
        for i in 0..1_000_000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let bits = if i % 2 == 0 {
                seed
            } else {
                (seed & 0xfffffffffffff) | ((990 + (i % 70)) << 52)
            };
            let mut n = [0];
            let got = k::gm_executor_seconds(bits, &mut n)
                .unwrap()
                .then_some(n[0]);
            assert_eq!(got, secs_to_ns(f64::from_bits(bits)), "input {bits:016x}");
            count += 1;
        }
        println!("{{\"seconds\":{count}}}");
        return;
    }
    for bits in [
        0,
        1,
        0x8000000000000000,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8000000000001,
        0x3ff0000000000000,
        0x4200000000000000,
        0x42112e0be826d694,
        0x42112e0be826d695,
        0x3e012e0be826d695,
    ] {
        let answer = secs_to_ns(f64::from_bits(bits));
        println!(
            "gm_test_seconds(bits: {bits}, ok: {}, n: {})",
            answer.is_some(),
            answer.unwrap_or(0)
        );
    }
    for minimum in [0, 16666666, 16666667, 16666668, 20000000, u64::MAX] {
        for held in [true, false] {
            for target in [8, 9, 10, 1000008, 1000009, 1000010, 250000009, 250000010] {
                let mut e = Executor {
                    last_target_ns: held.then_some(9),
                    min_period_ns: minimum,
                    ..Default::default()
                };
                let base = e.forecast_period_ns();
                let measured = e.update_period_ns(target);
                println!(
                    "gm_test_period(minimum: {minimum}, held: {held}, target: {target}, base: {base}, measured: {measured})"
                );
            }
        }
    }
    for hz in [1, 2, 3, 59, 60, 90, 120, 1000000000, u32::MAX] {
        let mut e = Executor::default();
        e.rate(&mut MetalDevice(false), 0, NonZeroU32::new(hz).unwrap())
            .unwrap();
        println!("gm_executor_rate(hz: {hz})=={}", e.min_period_ns);
    }
    for pending in [true, false] {
        for now in [
            0,
            9,
            10,
            11,
            u64::MAX - 2050000000,
            u64::MAX - 2049999999,
            u64::MAX,
        ] {
            NOW.set(now);
            println!(
                "gm_executor_expiry(pending: {pending}, now: {now}, began: 10)=={}",
                Executor::default().expires(&MetalDevice(pending), 0, 10)
            );
        }
    }
    for mode in 0..3 {
        for mask in 0..if mode == 2 { 16 } else { 2 } {
            let kept = mode == 1 && mask == 1;
            let fault = mode == 2 && mask & 1 != 0;
            let pending = mode == 2 && mask & 2 != 0;
            let resizing = mode == 2 && mask & 4 != 0;
            let paused = mode == 2 && mask & 8 != 0;
            for (now, bound, deadline, interrupt, updated, resumed) in [
                (10, 20, 0, false, 0, 0),
                (11, 20, 11, false, 0, 0),
                (11, 20, 11, true, 0, 0),
                (11, 20, 12, false, 0, 0),
                (11, 20, 31, false, 0, 0),
                (30, 20, 0, false, 0, 0),
                (31, 20, 0, false, 18, 12),
                (30, 20, 0, false, 12, 18),
                (29, 20, 0, false, 10, 10),
                (11, 20, 0, true, 0, 0),
                (20, 30, 0, false, 0, 0),
                (19, u64::MAX, 0, false, 0, 0),
                (16666687, u64::MAX, 0, false, 0, 0),
                (16666677, 1, 0, false, 0, 0),
                (16666686, 1, 0, false, 0, 0),
                (u64::MAX, 20, 0, false, u64::MAX, 0),
            ] {
                let mut e = Executor {
                    updates_enabled: mode != 0,
                    forecast_target: kept.then_some(20),
                    ..Default::default()
                };
                if mode == 2 {
                    e.source = Some(Source {
                        shared: Shared(
                            RefCell::new(Slot {
                                frame_thread: None,
                                idle: 0,
                                paused,
                                fault: fault.then(|| "fault".into()),
                                pending: pending.then(|| Pending {
                                    update: Update {
                                        target: 1.,
                                        target_presentation: 1.,
                                    },
                                }),
                                last_update_ns: updated,
                                last_resumed_ns: resumed,
                                awaiting_resize: resizing,
                            }),
                            paused,
                        ),
                        executor_pending: Default::default(),
                    });
                }
                NOW.set(now);
                FIRST.set(true);
                INTERRUPT.set(interrupt);
                STEP.set(0);
                PARK.set(0);
                let result = e.wait(&NoticeWake, (deadline != 0).then_some(deadline), bound);
                let (code, target) = match result {
                    Ok(Wait::Wake) if STEP.get() != 0 => (STEP.get(), 0),
                    Ok(Wait::Wake) => (1, 0),
                    Ok(Wait::Deadline) => (2, 0),
                    Ok(Wait::Update {
                        kind: TargetKind::Forecast,
                        target,
                        ..
                    }) => (5, target),
                    Ok(Wait::Update { .. }) => (9, 0),
                    Ok(Wait::Rest) => (6, 0),
                    Err(_) => (7, 0),
                };
                println!(
                    "gm_test_wait(mode: {mode}, now: {now}, bound: {bound}, deadline: {deadline}, interrupted: {interrupt}, kept: {kept}, fault: {fault}, paused: {paused}, pending: {pending}, resizing: {resizing}, updated: {updated}, resumed: {resumed}, code: {code}, forecast: {}, park: {}, target: {target})",
                    e.forecast_target.unwrap_or(0),
                    PARK.get()
                );
            }
        }
    }
}
