use crate::ffi;

use exact_data_seam::DataSource;
use exact_engine_api::{DrawCause, DrawFailure, DrawList, DrawRequest, Reply};
use exact_logic_abi::draw::Recorders;
use exact_logic_abi::Session;
use std::{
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
fn diagnostic(code: u32, text: &str, expected: usize, actual: u32) -> String {
    let mut bytes = vec![0; text.len() + 96];
    let n =
        ffi::ec_draw_message(code, text.as_bytes(), expected as u64, actual, &mut bytes).unwrap();
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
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
                    let roster = Roster::new(d.canvas_surfaces());
                    (Session::new(d), roster)
                }))
                .ok();
                if worker(0, false, executor.is_none()) == 3 {
                    stop.store(true, Release)
                }
                let mut recorders = Handles::default();
                for work in receive {
                    let prev = slots.fetch_add(1, Release);
                    if ffi::ec_queue(u32::try_from(prev).expect("queue credit"), false, false, 3)
                        .unwrap()
                        == 20
                    {
                        freed()
                    }
                    match work {
                        DrawWork::Retire(id) => {
                            if worker(2, false, false) == 2 {
                                recorders.remove(id);
                            }
                        }
                        DrawWork::Draw(req) => {
                            let unavailable = |code| {
                                Err(DrawFailure::Unavailable(diagnostic(
                                    code,
                                    &req.surface,
                                    0,
                                    0,
                                )))
                            };
                            let result = match worker(1, stop.load(Acquire), false) {
                                1 => catch_unwind(AssertUnwindSafe(|| {
                                    let (session, roster) = executor.as_mut().unwrap();
                                    let drawing = record(session, &mut recorders, roster, &req)?;
                                    let result = check(&drawing);
                                    if worker(4, false, result.is_err()) == 2 {
                                        recorders.remove(req.recorder);
                                        return Err(DrawFailure::Drawer(result.unwrap_err()));
                                    }
                                    Ok(drawing)
                                }))
                                .unwrap_or_else(|_| {
                                    if worker(5, false, false) == 3 {
                                        stop.store(true, Release)
                                    }
                                    unavailable(5)
                                }),
                                _ => unavailable(4),
                            };
                            settle(req.capability, Reply::Drawn(result))
                        }
                    }
                }
            })
            .map_err(|e| diagnostic(0, &e.to_string(), 0, 0))?;
        Ok(Self {
            send,
            reply,
            stopped,
            room,
        })
    }
    pub fn room(&self) -> usize {
        match ffi::ec_room(
            u32::try_from(self.room.load(Acquire)).expect("queue credit"),
            self.stopped.load(Acquire),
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
                u32::try_from(n).expect("queue credit"),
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
                    let reserved = self
                        .room
                        .compare_exchange_weak(n, op as _, AcqRel, Acquire)
                        .is_ok();
                    if ffi::ec_post(false, reserved).unwrap() == 2 {
                        break;
                    }
                }
            }
        }
        let sent = self.send.try_send(work);
        if ffi::ec_post(true, sent.is_ok()).unwrap() == 3 {
            self.room.fetch_add(1, Release);
        }
        sent
    }
}
fn record<D: DataSource, C>(
    session: &mut Session<D>,
    recorders: &mut Handles,
    roster: &Roster,
    r: &DrawRequest<C>,
) -> Result<DrawList, DrawFailure> {
    crate::extent(r.surface.len(), 1, 96).map_err(DrawFailure::Unavailable)?;
    let entry = roster.get(&r.surface);
    let arity = entry.copied().unwrap_or_default();
    let argc = crate::list(&r.args).unwrap_or(u32::MAX);
    let cause = match r.cause {
        DrawCause::Mount => 0,
        DrawCause::Arguments => 1,
        DrawCause::Geometry => 2,
        DrawCause::Style => 3,
    };
    let cause = match ffi::ec_draw(
        entry.is_some(),
        u64::try_from(arity).unwrap(),
        argc,
        u64::try_from(r.names.len()).unwrap(),
        cause,
    )
    .unwrap()
    {
        256 => return Err(DrawFailure::UnknownSurface(r.surface.clone())),
        257 => {
            return Err(DrawFailure::Unavailable(diagnostic(
                257, &r.surface, arity, argc,
            )))
        }
        258 => {
            return Err(DrawFailure::Drawer(diagnostic(
                258, &r.surface, arity, argc,
            )))
        }
        n => n,
    };
    let mut spans = vec![];
    let mut span = |s: &[u8]| -> Result<u64, DrawFailure> {
        let offset = u32::try_from(spans.len()).unwrap();
        crate::extent(s.len(), 1, offset).map_err(DrawFailure::Unavailable)?;
        let word = (u64::try_from(s.len()).unwrap() << 32) | u64::from(offset);
        spans.extend_from_slice(s);
        Ok(word)
    };
    crate::extent(r.names.len(), 1, 21).map_err(DrawFailure::Unavailable)?;
    let mut fields = vec![
        r.recorder,
        r.identity.generation as u64,
        r.identity.version,
        span(r.surface.as_bytes())?,
        span(&r.args)?,
        u64::try_from(r.names.len()).unwrap(),
    ];
    for name in &r.names {
        fields.push(span(name.as_bytes())?);
    }
    let mut frame = [0; 15];
    let count = ffi::ec_frame(
        r.time_ms.to_bits(),
        r.mounted_ms.to_bits(),
        cause,
        r.content.width.into(),
        r.content.height.into(),
        r.scale,
        r.environment
            .current_color
            .as_ref()
            .map_or(&[][..], |v| &v[..]),
        r.environment.rtl,
        r.environment.p3,
        &mut frame,
    )
    .unwrap();
    fields.extend_from_slice(&frame[..count as usize]);
    let length = ffi::labi_encode(1, &fields, &spans, &mut []).unwrap();
    if length >> 32 != 0 {
        return Err(abi_error(length));
    }
    let mut bytes = vec![0; length as usize];
    assert_eq!(
        ffi::labi_encode(1, &fields, &spans, &mut bytes).unwrap(),
        length
    );
    session
        .draw(recorders.borrow(r.recorder), &bytes)
        .map_err(DrawFailure::Unavailable)?;
    let data = session.output();
    crate::extent(data.len(), 1, 0).map_err(DrawFailure::Unavailable)?;
    let mut decoded = vec![0; 64];
    loop {
        let status = ffi::labi_decode(6, data, &[], &[], &mut decoded).unwrap();
        match status >> 32 {
            0 => break,
            99 => decoded.resize(
                crate::extent(decoded.len(), 2, 0).map_err(DrawFailure::Unavailable)?,
                0,
            ),
            _ => return Err(abi_error(status)),
        }
    }
    let view = |s: u64| {
        let start = usize::try_from(s & 0xffff_ffff).unwrap();
        &data[start..start + (s >> 32) as usize]
    };
    let end = 4 + decoded[3] as usize;
    let message = decoded[end + 1];
    if worker(3, false, message != u64::MAX) == 2 {
        recorders.remove(r.recorder);
        return Err(DrawFailure::Drawer(
            String::from_utf8(view(message).into()).unwrap(),
        ));
    }
    Ok(DrawList {
        lists: decoded[4..end].iter().map(|&s| view(s).to_vec()).collect(),
        wants_frame: decoded[end] != 0,
    })
}

fn abi_error(status: u64) -> DrawFailure {
    let mut message = vec![0; 512];
    let n = ffi::labi_message((status >> 32) as u32, &mut message).unwrap();
    message.truncate(n as usize);
    DrawFailure::Unavailable(String::from_utf8(message).unwrap())
}

struct Roster {
    names: Vec<u8>,
    ends: Vec<u32>,
    arities: Vec<usize>,
    slots: Vec<u32>,
}
impl Roster {
    fn new(rows: Vec<(String, usize)>) -> Self {
        let (mut names, mut ends, mut arities) = (vec![], vec![], vec![]);
        crate::extent(rows.len(), 1, 0).expect("roster count");
        for (name, arity) in rows {
            crate::extent(names.len() + name.len(), 1, 0).expect("roster length");
            names.extend_from_slice(name.as_bytes());
            ends.push(names.len().try_into().unwrap());
            arities.push(arity);
        }
        let mut slots = vec![0; crate::extent(ends.len(), 2, 0).expect("roster index")];
        assert_eq!(
            ffi::ec_index(&names, &ends, &mut slots).unwrap() as usize,
            ends.len()
        );
        Self {
            slots,
            names,
            ends,
            arities,
        }
    }
    fn get(&self, name: &str) -> Option<&usize> {
        let index = ffi::ec_roster(&self.names, &self.ends, &self.slots, name.as_bytes()).unwrap();
        self.arities.get(index as usize)
    }
}
#[derive(Default)]
struct Handles {
    ids: Vec<u64>,
    handles: Vec<Recorders>,
}
impl Handles {
    fn step(&mut self, key: u64, retire: bool) -> usize {
        loop {
            let action = ffi::ec_recorder(&mut self.ids, key, retire).unwrap();
            let i = usize::try_from(action & 0xffff_ffff).unwrap();
            match action >> 32 {
                0 | 3 => (),
                1 => self.handles.push(Default::default()),
                2 => {
                    self.handles.swap_remove(i);
                }
                4 => {
                    self.ids.resize(
                        crate::extent(self.ids.len(), 2, 8).expect("recorder capacity"),
                        0,
                    );
                    continue;
                }
                _ => unreachable!(),
            }
            return i;
        }
    }
    fn remove(&mut self, key: u64) {
        self.step(key, true);
    }
    fn borrow(&mut self, key: u64) -> &mut Recorders {
        let i = self.step(key, false);
        &mut self.handles[i]
    }
}

#[test]
fn room_tracks_stop_and_credit() {
    let (send, _receive) = mpsc::sync_channel(1);
    let carrier = DrawCarrier::<()> {
        send,
        reply: Arc::new(|_, _| {}),
        stopped: Arc::new(AtomicBool::new(false)),
        room: Arc::new(AtomicUsize::new(11)),
    };
    assert_eq!(carrier.room(), 11);
    carrier.stopped.store(true, Release);
    assert_eq!(carrier.room(), usize::MAX);
}

#[test]
fn retained_handles_and_surface_index() {
    let mut h = Handles::default();
    let mut rows = Vec::new();
    for i in 0..5000 {
        assert_eq!(h.step(i, false), i as usize);
        rows.push((i.to_string(), i as usize));
    }
    rows.push(("3".into(), 99));
    let roster = Roster::new(rows);
    for i in 0..5000 {
        assert_eq!(
            roster.get(&i.to_string()),
            Some(&if i == 3 { 99 } else { i })
        );
        assert_eq!(h.step(i as u64, false), i);
    }
    assert_eq!(roster.get("absent"), None);
    for i in 0..2500 {
        assert_eq!(h.step(i, true), i as usize);
        assert_eq!(h.step(4999 - i, false), i as usize);
    }
    for i in 0..2500 {
        assert_eq!(h.step(i, false), i as usize + 2500);
    }
}

#[test]
fn abi_error_through_drawing() {
    assert_eq!(
        abi_error(21u64 << 32),
        DrawFailure::Unavailable("logic ABI version differs".to_string())
    );
}
