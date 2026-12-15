use crate::ffi;
use exact_data_seam::exact_canvas::{Causes, Frame, Rgba};
use exact_data_seam::{DataSource, Value};
use exact_engine_api::{DrawCause, DrawFailure, DrawList, DrawRequest, Reply};
use exact_logic_abi::draw::{draw_request, read_draw_reply, Recorders};
use exact_logic_abi::Session;
use std::{
    collections::BTreeMap,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::*},
        mpsc::{self, SyncSender, TrySendError},
        Arc,
    },
};

#[derive(Debug)]
pub enum DrawWork<C> {
    Draw(DrawRequest<C>),
    Retire(u64),
}
pub struct DrawCarrier<C> {
    send: SyncSender<DrawWork<C>>,
    reply: Arc<dyn Fn(C, Reply) + Send + Sync>,
    stopped: Arc<AtomicBool>,
    room: Arc<AtomicUsize>,
}
fn worker(event: u32, stop: bool, err: bool) -> u32 {
    ffi::ec_worker(event, stop, err).unwrap()
}
impl<C> Drop for DrawCarrier<C> {
    fn drop(&mut self) {
        if worker(6, false, false) == 3 {
            self.stopped.store(true, Release)
        }
    }
}
impl<C: Send + 'static> DrawCarrier<C> {
    pub fn start<D: DataSource>(
        data: impl FnOnce() -> D + Send + 'static,
        reply: impl Fn(C, Reply) + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::start_checked(data, |_| Ok(()), reply, || {})
    }
    pub fn start_checked<D: DataSource>(
        data: impl FnOnce() -> D + Send + 'static,
        check: fn(&DrawList) -> Result<(), String>,
        reply: impl Fn(C, Reply) + Send + Sync + 'static,
        freed: impl Fn() + Send + 'static,
    ) -> Result<Self, String> {
        let cap = ffi::ec_queue(0, false, false, 0).unwrap() as usize;
        let (send, receive) = mpsc::sync_channel(cap);
        let room = Arc::new(AtomicUsize::new(cap));
        let stopped = Arc::new(AtomicBool::new(false));
        let reply = Arc::new(reply);
        let (slots, stop, settle) = (room.clone(), stopped.clone(), reply.clone());
        std::thread::Builder::new()
            .name("exact.draw".into())
            .spawn(move || {
                let mut executor = catch_unwind(AssertUnwindSafe(|| {
                    let d = data();
                    let roster = d.canvas_surfaces().into_iter().collect();
                    (Session::new(d), roster)
                }))
                .ok();
                if worker(0, false, executor.is_none()) == 3 {
                    stop.store(true, Release)
                }
                let mut recorders = BTreeMap::new();
                for work in receive {
                    let prev = slots.fetch_add(1, Release);
                    if ffi::ec_queue(prev as _, false, false, 3).unwrap() == 20 {
                        freed()
                    }
                    match work {
                        DrawWork::Retire(id) => {
                            if worker(2, false, false) == 2 {
                                recorders.remove(&id);
                            }
                        }
                        DrawWork::Draw(req) => {
                            let unavailable = |msg: &str| {
                                Err(DrawFailure::Unavailable(format!("{}: {msg}", req.surface)))
                            };
                            let result = match worker(1, stop.load(Acquire), false) {
                                1 => catch_unwind(AssertUnwindSafe(|| {
                                    let (session, roster) = executor.as_mut().unwrap();
                                    let drawing = record(session, &mut recorders, roster, &req)?;
                                    let result = check(&drawing);
                                    if worker(4, false, result.is_err()) == 2 {
                                        recorders.remove(&req.recorder);
                                        return Err(DrawFailure::Drawer(result.unwrap_err()));
                                    }
                                    Ok(drawing)
                                }))
                                .unwrap_or_else(|_| {
                                    if worker(5, false, false) == 3 {
                                        stop.store(true, Release)
                                    }
                                    unavailable("drawer panicked")
                                }),
                                _ => unavailable("drawing executor stopped"),
                            };
                            settle(req.capability, Reply::Drawn(result))
                        }
                    }
                }
            })
            .map_err(|e| format!("the drawing worker did not start: {e}"))?;
        Ok(Self {
            send,
            reply,
            stopped,
            room,
        })
    }
    pub fn room(&self) -> usize {
        match ffi::ec_queue(
            self.room.load(Acquire) as _,
            self.stopped.load(Acquire),
            false,
            1,
        )
        .unwrap()
        {
            u32::MAX => usize::MAX,
            n => n as usize,
        }
    }
    pub fn post(&self, work: DrawWork<C>) -> Result<(), TrySendError<DrawWork<C>>> {
        loop {
            let n = self.room.load(Acquire);
            let op = ffi::ec_queue(
                n as _,
                self.stopped.load(Acquire),
                matches!(work, DrawWork::Retire(_)),
                2,
            )
            .unwrap();
            match op {
                17 => return Err(TrySendError::Disconnected(work)),
                18 => {
                    let DrawWork::Draw(r) = work else {
                        unreachable!()
                    };
                    (self.reply)(r.capability, Reply::Drawn(Err(DrawFailure::Full)));
                    return Ok(());
                }
                19 => return Err(TrySendError::Full(work)),
                _ => {
                    if self
                        .room
                        .compare_exchange_weak(n, op as _, AcqRel, Acquire)
                        .is_ok()
                    {
                        break;
                    }
                }
            }
        }
        let sent = self.send.try_send(work);
        if sent.is_err() {
            self.room.fetch_add(1, Release);
        }
        sent
    }
}
fn record<D: DataSource, C>(
    session: &mut Session<D>,
    recorders: &mut BTreeMap<u64, Recorders>,
    roster: &BTreeMap<String, usize>,
    r: &DrawRequest<C>,
) -> Result<DrawList, DrawFailure> {
    let entry = roster.get(&r.surface);
    let arity = entry.copied().unwrap_or_default();
    let argc = crate::list(&r.args).unwrap_or(u32::MAX);
    let cause = match r.cause {
        DrawCause::Mount => 0,
        DrawCause::Arguments => 1,
        DrawCause::Geometry => 2,
        DrawCause::Style => 3,
    };
    let cause =
        match ffi::ec_draw(entry.is_some(), arity as _, argc, r.names.len() as _, cause).unwrap() {
            256 => return Err(DrawFailure::UnknownSurface(r.surface.clone())),
            257 => {
                return Err(DrawFailure::Unavailable(
                    "draw arguments are not a list".into(),
                ))
            }
            258 => {
                return Err(DrawFailure::Drawer(format!(
                    "{} expects {arity} arguments, received {argc}",
                    r.surface
                )))
            }
            n => Causes(n as u8),
        };
    let Value::List(args) = Value::from_bytes(&r.args).unwrap() else {
        unreachable!()
    };
    let (width, height, scale) = (
        f64::from(r.content.width),
        f64::from(r.content.height),
        r.scale,
    );
    let frame = Frame {
        time: r.time_ms,
        mounted: r.mounted_ms,
        cause,
        width,
        height,
        scale,
        pixel_width: ffi::ec_pixel(width, scale).unwrap(),
        pixel_height: ffi::ec_pixel(height, scale).unwrap(),
    };
    let bytes = draw_request(&exact_data_seam::DrawRequest {
        canvas: r.recorder,
        generation: r.identity.generation,
        seq: r.identity.version,
        surface: &r.surface,
        args: &args,
        names: &r.names,
        frame,
        current_color: r.environment.current_color.map(|[r, g, b, a]| Rgba {
            r,
            g,
            b,
            a: ffi::ec_alpha(a).unwrap(),
        }),
        rtl: r.environment.rtl,
        p3: r.environment.p3,
    })
    .map_err(DrawFailure::Unavailable)?;
    session
        .draw(recorders.entry(r.recorder).or_default(), &bytes)
        .map_err(DrawFailure::Unavailable)?;
    let reply = read_draw_reply(session.output()).map_err(DrawFailure::Unavailable)?;
    if worker(3, false, reply.error.is_some()) == 2 {
        recorders.remove(&r.recorder);
        return Err(DrawFailure::Drawer(reply.error.unwrap()));
    }
    Ok(DrawList {
        lists: reply.lists,
        wants_frame: reply.wants_frame,
    })
}
