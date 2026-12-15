//! The calling thread owns one world, its device and its presentation ledger.
include!("api.rs");
mod codes;
use codes::*;

mod channel;
mod forecast;
mod host;
mod ledger;
mod record;
mod windows;
#[cfg(exact_game_two_contacts)]
pub use channel::ContactEdge;
pub use channel::{channel, channel_with_wake, Handle, Notices, Posted, Unsent, UnsentKind};
pub use exact_gpu_device::{FrameExecutor, NoticeWake, TargetKind, Wait};
pub use forecast::Forecast;
pub use host::*;
pub use ledger::{Outcomes, Reading, MAX_PICTURES, MAX_STAMPS};
pub use record::Snapshot;
pub use windows::{WindowEnd, WindowId, WindowWait};

pub(crate) fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

use channel::Notice;
use exact_game_host::{
    Event, Failed, Format, Frame, FrameAnswer, HostTime, Input, Made, Next, Refusal, ViewFacts,
    WallTime, World,
};
use exact_gpu_device::{
    Command, Device, PresentTarget, Presentation, Reply, ReplyBody, SubmissionId, SurfaceId,
};

use std::time::Duration;
/// Arguments and envelope are borrowed only while constructing the world.
pub struct Launch<'a, M, W> {
    pub make: M,
    pub args: &'a str,
    /// Wall time sampled by the caller at the mount notification.
    pub at: WallTime,
    pub kept: Option<&'a [u8]>,
    pub window: W,
    pub facts: ViewFacts,
}

/// A turn either took a frame, reached a wait, or released the mount.
#[derive(Debug)]
pub enum Turn {
    Frame(FrameAnswer),
    Wait(Next),
    Ended,
}

fn counts(s: &[u64]) -> Outcomes {
    Outcomes {
        presented: gm_observe(s, 0).unwrap(),
        skipped: gm_observe(s, 1).unwrap(),
        not_reported: gm_observe(s, 2).unwrap(),
        unmeasured: gm_observe(s, 3).unwrap(),
    }
}
fn outcome(s: &[u64]) -> Presentation {
    match s[141] {
        1 => Presentation::NotReported,
        2 => Presentation::PresentSkipped,
        3 => Presentation::Presented { at: s[142] },
        _ => unreachable!(),
    }
}
fn grade(p: &Presentation) -> (u64, u64) {
    match p {
        Presentation::NotReported => (1, 0),
        Presentation::PresentSkipped => (2, 0),
        Presentation::Presented { at } => (3, *at),
    }
}
fn timing(s: &[u64]) -> FrameTiming {
    FrameTiming {
        clock: exact_game_host::FrameClock {
            began: HostTime(s[0]),
            target: HostTime(s[1]),
            period: s[2],
        },
        kind: match s[3] {
            0 => TargetKind::Display,
            1 => TargetKind::Forecast,
            _ => unreachable!(),
        },
    }
}
fn emit(s: &[u64], mut output: impl FnMut(Reading)) {
    if s[140] != 0 {
        output(Reading::Picture {
            id: SubmissionId(s[143]),
            update: timing(&s[144..]),
            outcome: outcome(s),
        })
    }
    for &stamp in &s[1024..1024 + usize::try_from(s[137]).unwrap()] {
        output(Reading::Input {
            stamp: HostTime(stamp),
            shown: HostTime(s[138]),
        })
    }
}
// K chooses every probe, including the fallback before the first run.
fn drawn_for(runs: &[u64], id: SubmissionId, current: SurfaceId) -> SurfaceId {
    let mut q = [
        0,
        u64::try_from(runs.len() / 2).unwrap(),
        current.0.into(),
        0,
        0,
    ];
    loop {
        let start = usize::try_from(q[3]).unwrap() * 2;
        let len = usize::try_from(q[4]).unwrap() * 2;
        if gm_lookup(&mut q, &runs[start..start + len], id.0).unwrap() {
            return SurfaceId(q[2].try_into().unwrap());
        }
        assert_ne!(q[4], 0, "missing run loan");
    }
}

fn encode(batch: &[Reply], words: &mut Vec<u64>, runs: &[u64], current: SurfaceId) {
    words.clear();
    for reply in batch {
        let mut drawn = 0;
        let (kind, arg) = match &reply.body {
            ReplyBody::Committed => (1, 0),
            ReplyBody::Presentation(p) => {
                let (g, t) = grade(p);
                (g + 1, t)
            }
            #[cfg(not(target_arch = "wasm32"))]
            ReplyBody::PresentSkipped { surface } => {
                drawn = drawn_for(runs, reply.submission, current).0.into();
                (5, surface.0 as u64)
            }
            ReplyBody::Fault { command_index, .. } => {
                (6, command_index.map_or(0, |i| i as u64 + 1))
            }
            ReplyBody::Refused(_) => (7, 0),
            ReplyBody::DeviceLost { generation } => (8, *generation as u64),
            ReplyBody::Readback { .. } => (9, 0),
            _ => (0, 0),
        };
        words.extend([
            reply.submission.0,
            reply.generation.into(),
            kind,
            arg,
            drawn,
        ]);
    }
}
fn failure(code: u64) -> Failed {
    Refusal(
        match code {
            2 => "supply the refused envelope to set aside",
            3 => "restore a world within its input bounds",
            4 => "executor missed its presentation expiry; supply a terminal reply",
            5 => "advance the executor poll deadline after draining ready replies",
            6 => "return the live input count and the remaining queue occupancy",
            7 => "device generation exhausted; remount",
            8 => "open the replacement device at the requested generation",
            _ => unreachable!(),
        }
        .into(),
    )
    .into()
}
pub struct Mount<E, D: Device, H: FrameHost<D>> {
    host: H,
    device: Option<D>,
    world: Option<Box<dyn World<E>>>,
    notices: Notices<E, H::Window>,
    window: Option<H::Window>,
    format: Option<Format>,
    back: usize,
    state: Box<[u64; 1728]>,
    runs: Vec<u64>,
}
impl<E, D: Device, H: FrameHost<D>> Mount<E, D, H> {
    pub fn open<M>(
        host: H,
        device: D,
        notices: Notices<E, H::Window>,
        launch: Launch<'_, M, H::Window>,
    ) -> Result<Option<Self>, Refusal>
    where
        M: FnOnce(&str, Option<&[u8]>, WallTime) -> Result<Made<E>, Refusal>,
    {
        let Launch {
            make,
            args,
            at,
            kept,
            window,
            facts,
        } = launch;
        let mut m = Self {
            host,
            device: Some(device),
            world: None,
            notices,
            window: None,
            format: None,
            back: 0,
            state: Box::new([0; 1728]),
            runs: vec![],
        };
        m.state[TERMINAL_F] = at.0;
        let mut start = Some((window, facts, at));
        let mut ctor = Some(make);
        let mut why = None;
        let r = m
            .drive(1, Duration::ZERO, |op, m| {
                match op {
                    BIND_OP => {
                        m.notices.shared.wake.bind();
                        let (w, f, t) = start.take().unwrap();
                        lock(&m.notices.windows).launch(w, f, t);
                        m.state[ENDED_F] = (m.notices.shared.read(0) == 2) as u64;
                    }
                    FORMAT_OP => {
                        m.state[GEN_F] = m.device.as_ref().unwrap().generation().into();
                        m.format = Some(m.host.format())
                    }
                    MAKE_OP => {
                        let (world, occupancy) = match ctor.take().unwrap()(args, kept, at)? {
                            Made::Ready { world, occupancy } => (world, occupancy),
                            Made::SetAside {
                                fresh,
                                occupancy,
                                why: r,
                            } => {
                                why = Some(r);
                                (fresh, occupancy)
                            }
                        };
                        m.world = Some(world);
                        m.state[ENTRIES_F] = occupancy.entries as u64;
                        m.state[BYTES_F] = occupancy.post_bytes as u64;
                        m.state[V_F] = why.is_some() as u64;
                        m.state[X_F] = kept.is_some() as u64;
                    }
                    ASIDE_OP => m.host.envelope(kept.unwrap(), why.as_ref())?,
                    _ => unreachable!(),
                }
                Ok(())
            })
            .map_err(|e| e.why)?;
        Ok(match r {
            Some(_) => Some(m),
            None => None,
        })
    }
    pub fn host(&self) -> &H {
        &self.host
    }
    pub fn counts(&self) -> Outcomes {
        counts(&*self.state)
    }
    pub fn unsettled_picture(&self) -> Option<SubmissionId> {
        (gm_observe(&*self.state, 6).unwrap() != 0)
            .then(|| SubmissionId(gm_observe(&*self.state, 7).unwrap()))
    }
    pub fn retained_stamps(&self) -> usize {
        gm_observe(&*self.state, 4).unwrap().try_into().unwrap()
    }
    #[cfg(debug_assertions)]
    pub fn receipt_indexes(&self) -> usize {
        gm_observe(&*self.state, 5).unwrap().try_into().unwrap()
    }
    pub fn turn(&mut self, bound: Duration) -> Result<Turn, Failed> {
        self.drive(2, bound, |_, _| unreachable!())
            .map(Option::unwrap)
    }
    pub fn run(&mut self, bound: Duration) -> Result<(), Failed> {
        self.drive(3, bound, |_, _| unreachable!()).map(|_| ())
    }

    fn drive(
        &mut self,
        mut action: u32,
        bound: Duration,
        mut opening: impl FnMut(u32, &mut Self) -> Result<(), Refusal>,
    ) -> Result<Option<Turn>, Failed> {
        let mut wake = None;
        let mut notice = None;
        let mut batch = Vec::<Reply>::new();
        let mut words = vec![];
        let mut frame = Frame {
            commands: vec![],
            bytes: vec![],
        };
        let mut answer = None;
        let mut binding = None;
        let mut owner = None;
        let mut arriving = None;
        let mut replacement = None;
        let mut save = vec![];
        let mut problem: Option<Failed> = None;
        let mut first: Option<Failed> = None;
        let mut text = String::new();
        let mut record = exact_game_host::RecordAnswer::default();
        self.state[BOUND_F] = crate::forecast::nanos(bound, false, false).unwrap();
        loop {
            let op = ffi::gm_step(&mut *self.state, &mut words, action)
                .unwrap_or_else(|e| panic!("{e:?} at pc {}", self.state[PC_F]));
            action = 0;
            match op {
                SERIAL_PANIC_OP => panic!("submission ids exhausted"),
                PANIC_OP => panic!("mount ledger invariant violated"),
                CANCEL_OP => return Ok(None),
                READY_OP | END_OP => return Ok(Some(Turn::Ended)),
                ERROR_OP => return Err(first.unwrap()),
                FRAME_OP => return Ok(Some(Turn::Frame(answer.take().unwrap()))),
                WAIT_OP => {
                    return Ok(Some(Turn::Wait(match self.state[IDLE_F] {
                        0 => Next::Frame,
                        1 => Next::Rest,
                        2 => Next::Sleep(HostTime(self.state[DEADLINE_F])),
                        _ => unreachable!(),
                    })))
                }
                BIND_OP | FORMAT_OP | MAKE_OP | ASIDE_OP => {
                    if let Err(e) = opening(op, self) {
                        problem = Some(e.into());
                        self.state[FAILED_F] = 1;
                    }
                    continue;
                }
                _ => {}
            }
            let s = &mut *self.state;
            let shared = &self.notices.shared;
            let pixels = [
                u32::try_from(s[WIDTH_F]).unwrap(),
                u32::try_from(s[HEIGHT_F]).unwrap(),
            ];
            let result = (|| -> Result<(), Failed> {
                match op {
                    KEEP_ERROR_OP => {
                        first = Some(if s[ERROR_F] == 1 {
                            problem.take().unwrap()
                        } else {
                            failure(s[ERROR_F])
                        })
                    }
                    REFUSE_OP => self
                        .host
                        .output(Output::Refused(first.as_ref().unwrap().why.clone())),
                    RESET_ERROR_OP => self
                        .host
                        .output(Output::Refused(problem.take().unwrap().why)),
                    ENDED_OP => s[ENDED_F] = (shared.read(0) == 2) as u64,
                    INIT_OP => s[ENDED_F] = shared.op(0, s[ENTRIES_F], s[BYTES_F]) as u64,
                    FRESH_OP => self.host.output(Output::FreshPresses),
                    SHADERS_OP => {
                        let d = replacement.as_mut().or(self.device.as_mut()).unwrap();
                        self.world.as_mut().unwrap().shaders(
                            self.format.unwrap(),
                            u32::try_from(s[V_F]).unwrap(),
                            &mut |b| self.host.executor().register(d, b),
                        )?;
                    }
                    ARM_OP => wake = Some(self.notices.wake()),
                    FEEDBACK_OP => s[FEEDBACK_F] = shared.wake.take_feedback() as u64,
                    NOW_OP => s[NOW_F] = self.host.monotonic().0,
                    WALL_OP => s[TERMINAL_F] = self.host.wall().0,
                    WALL_EVENT_OP => s[WHEN_F] = self.host.wall().0,
                    POLL_BY_OP => {
                        let by = self.host.executor().poll_by(self.device.as_ref().unwrap());
                        s[V_F] = by.is_some() as u64;
                        s[X_F] = by.unwrap_or(0)
                    }
                    UPDATES_OP => self
                        .host
                        .executor()
                        .updates(s[ENABLE_F] != 0)
                        .map_err(Refusal)?,
                    PARK_OP => {
                        s[WAIT_F] = match self
                            .host
                            .executor()
                            .wait(
                                wake.as_ref().unwrap(),
                                (s[TIMED_F] != 0).then_some(s[DEADLINE_F]),
                                s[BOUND_F],
                            )
                            .map_err(Refusal)?
                        {
                            Wait::Update {
                                target,
                                period,
                                kind,
                                binding: b,
                            } => {
                                binding = Some(b);
                                s[TARGET_F] = target;
                                s[PERIOD_F] = period;
                                s[KIND_F] = kind as u64;
                                0
                            }
                            Wait::Wake => 1,
                            Wait::Deadline => 2,
                            Wait::Rest => 3,
                        }
                    }
                    INTERRUPT_OP => {
                        s[V_F] = wake.as_ref().unwrap().interrupted() as u64;
                        s[X_F] = shared.read(1);
                        s[Y_F] = lock(&self.notices.windows).pending() as u64;
                    }
                    RELEASE_OP => {
                        binding.take();
                    }
                    ABORT_OP => {
                        binding.take();
                        replacement.take();
                        arriving.take();
                        notice.take();
                    }
                    FITS_OP => {
                        s[FITS_F] = self.host.fits(self.device.as_mut().unwrap(), pixels) as u64
                    }
                    DRAW_OP => {
                        frame.commands.clear();
                        frame.bytes.clear();
                        let a = self
                            .world
                            .as_mut()
                            .unwrap()
                            .frame(timing(&s[BEGAN_F..]).clock, &mut frame)?;
                        s[V_F] = frame.commands.len() as u64;
                        s[X_F] = a.inputs.clamped as u64;
                        s[ADMITTED_F] = a.inputs.admitted as u64;
                        s[REMAIN_F] = a.occupancy.entries as u64;
                        s[COSTS_F] = a.occupancy.post_bytes as u64;
                        s[PICTURE_F] = a.picture.is_some() as u64;
                        s[RATE_F] = a.max_hz.get().into();
                        s[REQUESTED_F] = match a.next {
                            Next::Frame => 0,
                            Next::Rest => 1,
                            Next::Sleep(t) => {
                                s[FUTURE_F] = t.0;
                                2
                            }
                        };
                        answer = Some(a);
                    }
                    PRESENT_OP => frame.commands.push(Command::Present {
                        target: PresentTarget::Surface {
                            surface: SurfaceId(u32::try_from(s[SURFACE_F]).unwrap()),
                            texture: answer.as_ref().unwrap().picture.unwrap(),
                        },
                    }),
                    SUBMIT_OP => self
                        .device
                        .as_mut()
                        .unwrap()
                        .submit(SubmissionId(s[SERIAL_F]), &frame),
                    GROW_OP => {
                        self.runs.truncate(2 * usize::try_from(s[V_F]).unwrap());
                        self.runs.extend([s[SERIAL_F], s[SURFACE_F]]);
                    }
                    CONSUME_OP => {
                        shared.op(2, s[V_F], s[X_F]);
                    }
                    RATE_OP => self
                        .host
                        .executor()
                        .rate(
                            self.device.as_mut().unwrap(),
                            SurfaceId(u32::try_from(s[SURFACE_F]).unwrap()),
                            (u32::try_from(s[RATE_F]).unwrap()).try_into().unwrap(),
                        )
                        .map_err(Refusal)?,
                    RECORD_OP => {
                        text.clear();
                        record = self
                            .world
                            .as_mut()
                            .unwrap()
                            .record(&mut text)
                            .unwrap_or_else(|r| exact_game_host::RecordAnswer {
                                sequence: None,
                                refused: vec![r],
                            });
                        s[V_F] = record.refused.len() as u64;
                        s[X_F] = 0;
                        s[Y_F] = record.sequence.is_some() as u64;
                    }
                    RECORD_ERROR_OP => self.host.output(Output::Refused(
                        record.refused[usize::try_from(s[X_F]).unwrap()].clone(),
                    )),
                    REPORT_OP => {
                        s[Z_F] = shared.records.publish(
                            &mut self.back,
                            Snapshot {
                                sequence: record.sequence.unwrap(),
                                text: std::mem::take(&mut text),
                            },
                        ) as u64
                    }
                    RECORD_READY_OP => self.host.output(Output::RecordReady),
                    PENDING_OP => {
                        s[LEFT_F] = shared.read(1) + 1;
                        s[THROUGH_F] = shared.read(5);
                    }
                    RECEIVE_OP => {
                        s[THROUGH_F] = shared.read(5);
                        notice = match self.notices.recv() {
                            Ok(n) => Some(n),
                            Err(status) => {
                                s[NOTICE_F] = match status {
                                    1 => 1,
                                    9 => 0,
                                    _ => unreachable!(),
                                };
                                None
                            }
                        };
                        if let Some(n) = &notice {
                            s[NOTICE_F] = match n {
                                Notice::Input(p) => {
                                    let (t, bytes) = p.charge();
                                    s[ARG_F] = t.0;
                                    s[CHARGE_F] = bytes as u64;
                                    if let Posted::Focus {
                                        focused: false,
                                        wall,
                                        ..
                                    } = p
                                    {
                                        s[STAMP_F] = wall.0;
                                        3
                                    } else {
                                        2
                                    }
                                }
                                Notice::Size(id, _) => {
                                    s[ARG_F] = id.0;
                                    4
                                }
                                Notice::Visibility(a, t) => {
                                    s[ARG_F] = *a as u64;
                                    s[STAMP_F] = t.0;
                                    5
                                }
                                Notice::Active(a, t) => {
                                    s[ARG_F] = *a as u64;
                                    s[STAMP_F] = t.0;
                                    6
                                }
                                Notice::Pressure(..) => 7,
                                Notice::Detach(t, a) => {
                                    s[ARG_F] = *a as u64;
                                    s[STAMP_F] = t.0;
                                    8
                                }
                            }
                        }
                    }
                    ADMIT_OP => {
                        let Notice::Input(v) = notice.take().unwrap() else {
                            unreachable!()
                        };
                        let world = self.world.as_mut().unwrap();
                        let r = match v {
                            Posted::Device { at, event } => {
                                world.admit(Input::Device { at, event })
                            }
                            Posted::Post { at, text } => {
                                world.admit(Input::Post { at, text: &text })
                            }
                            Posted::Focus { at, focused, .. } => {
                                world.admit(Input::Focus { at, focused })
                            }
                        };
                        s[V_F] = r.is_err() as u64;
                        if let Err(e) = r {
                            problem = Some(e.into())
                        }
                    }
                    SIZE_OP | VIEW_OP => {
                        let facts = if op == SIZE_OP {
                            let Notice::Size(_, slot) = notice.take().unwrap() else {
                                unreachable!()
                            };
                            let value = lock(&slot).take().unwrap();
                            value
                        } else {
                            let (_, f): &(_, ViewFacts) = arriving.as_ref().unwrap();
                            *f
                        };
                        let [x, y] = self.world.as_mut().unwrap().view(facts)?;
                        s[WIDTH_F] = x.into();
                        s[HEIGHT_F] = y.into()
                    }
                    RESIZE_OP => self.host.resize(self.device.as_mut().unwrap(), pixels)?,
                    PRESSURE_OP => {
                        let Notice::Pressure(m, t) = notice.take().unwrap() else {
                            unreachable!()
                        };
                        self.world.as_mut().unwrap().pressure(m, t)
                    }
                    SAVE_OP => save = self.world.as_mut().unwrap().save(WallTime(s[WHEN_F]))?,
                    STORE_OP => self.host.envelope(&save, None)?,
                    STATE_OP => self.world.as_mut().unwrap().state(
                        match s[EVENT_F] {
                            1 => Event::Hide,
                            2 => Event::Show,
                            3 => Event::Interrupt,
                            4 => Event::Restore,
                            5 => Event::Lose,
                            6 => Event::Recover,
                            7 => Event::Detach,
                            _ => unreachable!(),
                        },
                        WallTime(s[WHEN_F]),
                    )?,
                    VISIBLE_OP => self
                        .host
                        .executor()
                        .visible(self.device.as_mut().unwrap(), s[VISIBLE_F] != 0)
                        .map_err(Refusal)?,
                    TAKE_END_OP => {
                        let end = lock(&self.notices.windows).take_end();
                        s[ENDID_F] = 0;
                        if let Some((id, t, f, w)) = end {
                            s[ENDID_F] = id.0;
                            s[ENDAT_F] = t.0;
                            s[AFTER_F] = f;
                            owner = w
                        }
                    }
                    TAKE_OWNER_OP => owner = self.window.take(),
                    DROP_OWNER_OP => {
                        owner.take();
                    }
                    COMPLETE_OP => {
                        s[V_F] = lock(&self.notices.windows).complete(WindowId(s[ENDID_F])) as u64
                    }
                    TIMEOUT_OP => self
                        .host
                        .output(Output::WindowTimeout(WindowId(s[ENDID_F]))),
                    TAKE_ARRIVAL_OP => {
                        let arrival = lock(&self.notices.windows).take_arrival(s[THROUGH_F]);
                        s[ENDID_F] = 0;
                        if let Some((id, w, f, t)) = arrival {
                            s[ENDID_F] = id.0;
                            s[ENDAT_F] = t.0;
                            arriving = Some((w, f))
                        }
                    }
                    HAS_WINDOW_OP => s[V_F] = lock(&self.notices.windows).pending() as u64,
                    CLEAR_OP => {
                        arriving.take();
                    }
                    ATTACH_OP => {
                        let w = arriving
                            .as_ref()
                            .map(|v| &v.0)
                            .or(self.window.as_ref())
                            .unwrap();
                        let d = replacement.as_mut().or(self.device.as_mut()).unwrap();
                        s[SURFACE_F] = self.host.attach(d, w, pixels)?.0.into()
                    }
                    INSTALL_OP => self.window = Some(arriving.take().unwrap().0),
                    DETACH_OP => {
                        s[V_F] = (self.host.detach(self.device.as_mut().unwrap())?
                            == Closure::DeviceLost) as u64
                    }
                    SEAL_OP => {
                        shared.op(1, 0, 0);
                        lock(&self.notices.windows).seal(WallTime(s[TERMINAL_F]));
                    }
                    RETIRE_OP => {
                        self.world.take();
                        self.device.take();
                        self.window.take();
                        self.notices.retire();
                    }
                    POLL_OP | GENERATION_OP => {
                        batch = if op == POLL_OP {
                            replacement
                                .as_mut()
                                .or(self.device.as_mut())
                                .unwrap()
                                .poll()
                        } else if let Some(d) = self.device.as_mut() {
                            self.host.executor().end_generation(d)
                        } else {
                            self.host.executor().close_retained_generation()
                        };
                        s[TOTAL_F] = batch.len().try_into().unwrap();
                        words.clear();
                    }
                    PAGE_OP => {
                        let base = usize::try_from(s[BASE_F]).unwrap();
                        let len = usize::try_from(s[PAGE_LEN_F]).unwrap();
                        let n = usize::try_from(s[RUNS_F]).unwrap();
                        encode(
                            &batch[base..base + len],
                            &mut words,
                            &self.runs[..2 * n],
                            SurfaceId(s[SURFACE_F].try_into().unwrap()),
                        );
                    }
                    CLOSE_DEVICE_OP => {
                        if let Some(d) = self.device.as_mut() {
                            self.host.close_lost(d)
                        }
                        self.device.take();
                    }
                    RECOVER_OP => {
                        let d = self
                            .host
                            .executor()
                            .recover(self.device.take(), u32::try_from(s[V_F]).unwrap())
                            .map_err(Refusal)?;
                        s[V_F] = d.generation().into();
                        replacement = Some(d)
                    }
                    ADOPT_OP => self.device = replacement.take(),
                    EXPIRES_OP => {
                        let j = usize::try_from(s[ROW_F]).unwrap();
                        s[V_F] = self.host.executor().expires(
                            self.device.as_ref().unwrap(),
                            SubmissionId(s[j]),
                            s[j + 1],
                        )
                    }
                    REPLY_OP | REPLY_ERROR_OP => {
                        let reply = &batch[usize::try_from(s[BASE_F]).unwrap()
                            + usize::try_from(s[POS_F]).unwrap() / 5
                            - 1];
                        if op == REPLY_OP {
                            self.world
                                .as_mut()
                                .unwrap()
                                .replies(std::slice::from_ref(reply))
                        } else {
                            let why = match &reply.body {
                                ReplyBody::Fault { reason, .. } => reason,
                                ReplyBody::Refused(r) => &r.reason,
                                _ => unreachable!(),
                            };
                            self.host.output(Output::Refused(Refusal(why.clone())))
                        }
                    }
                    EMIT_OP => emit(s, |v| self.host.output(Output::Reading(v))),
                    TELL_OP => {
                        let body = match outcome(s) {
                            #[cfg(not(target_arch = "wasm32"))]
                            Presentation::PresentSkipped => ReplyBody::PresentSkipped {
                                surface: SurfaceId(u32::try_from(s[149]).unwrap()),
                            },
                            p => ReplyBody::Presentation(p),
                        };
                        self.world.as_mut().unwrap().replies(&[Reply {
                            submission: SubmissionId(s[143]),
                            generation: u32::try_from(s[GEN_F]).unwrap(),
                            body,
                        }])
                    }
                    _ => panic!("unknown mount request {op}, pc {}", s[PC_F]),
                }
                Ok(())
            })();
            if let Err(e) = result {
                problem = Some(e);
                s[FAILED_F] = 1
            }
        }
    }
}
impl<E, D: Device, H: FrameHost<D>> Drop for Mount<E, D, H> {
    fn drop(&mut self) {
        let _ = self.drive(4, Duration::ZERO, |_, _| unreachable!());
    }
}
