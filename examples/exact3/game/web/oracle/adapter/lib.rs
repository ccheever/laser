//! The browser's shell over one session (LLP 1183 D10, D11): bytes in and out,
//! refusal codes, the wasm panic receipt and the one session an instance admits.
//! The world, its renderer, its views and its clock are the session's.
#![deny(unsafe_code)]
#[allow(unsafe_code)]
mod bindings {
    include!(env!("WEB_ABI"));
}
#[doc(hidden)]
pub use bindings::ffi as k;
extern crate self as exact_game_web;
mod bridge;
#[doc(hidden)]
pub mod devices;
mod event;
mod exports;
mod frame;
mod holding;
#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
mod reload;
#[cfg(not(target_arch = "wasm32"))]
pub mod schema;
#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
#[doc(hidden)]
pub mod wide;
pub use bridge::{bridge_holding, bridge_messages, Bridge, HostRecord};
#[cfg(any(target_arch = "wasm32", test))]
#[doc(hidden)]
pub mod panic;

use core::{Game, Identity, Sim, ViewId};
use exact_game_session::Seed::{TimeTruncated, Unguarded};
pub use exact_game_session::{core, Entry, Reader, Renderer, Unread, KEPT};
use exact_game_session::{refusal, Origin, Refusal, CAP};
pub use exact_game_session::{DeliverySeed, Seed};
pub use exact_gpu_device::Capabilities;
use exact_gpu_device::Frame;

pub trait WebGame: Game {
    fn producers(renderer: &mut Renderer);

    fn renderer(capabilities: Capabilities, generation: u32, lifetime: u64) -> Renderer {
        Renderer::single(capabilities, generation, lifetime)
    }

    fn identity() -> Identity;

    fn inspect(_: &Sim) -> String {
        "{}".into()
    }
}

type DeferredApply =
    fn(&mut exact_game_session::Session<()>, Box<dyn std::any::Any>) -> Result<(), Refusal>;
type Deferred = Box<dyn FnOnce(&mut exact_game_session::Session<()>) -> Result<(), Refusal>>;
pub struct Session {
    pub bytes: Vec<u8>,
    pub output: Vec<u8>,
    pub message: String,

    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    pub code: &'static str,
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    refusal: Vec<u8>,
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    poison_code: [u8; 5],
    session: exact_game_session::Session<()>,
    inspect: fn(&Sim) -> String,
    frame: k::WebFrame,
    pending_stamp: [u64; 1],
    queued: Vec<k::WebItem>,
    loans: Vec<Option<(Vec<u8>, Option<Deferred>)>>,
    clamped: u64,
}

#[cfg(target_arch = "wasm32")]
const _: () = {
    use exact_game_session::{Session as GameSession, ViewStorage};
    const fn storage_bytes<V: ViewStorage>(_: fn(&Session) -> &GameSession<V>) -> usize {
        std::mem::size_of::<V>()
    }
    assert!(storage_bytes(|browser| &browser.session) == 0);
};

impl Session {
    pub fn new(generation: u32, identity: u64) -> Self {
        Self {
            bytes: vec![],
            output: vec![],
            message: String::new(),
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            code: "",
            #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
            refusal: vec![],
            #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
            poison_code: {
                let mut bytes = [0; 5];
                let slot = k::gw_message_slot(true, cfg!(panic = "immediate-abort")).unwrap();
                assert_eq!(k::gw_message_code(&mut bytes, slot).unwrap(), 5);
                bytes
            },
            session: exact_game_session::Session::new_single(generation, identity),
            inspect: |_| "{}".into(),
            frame: Default::default(),
            pending_stamp: [f64::NAN.to_bits()],
            queued: vec![],
            loans: vec![],
            clamped: 0,
        }
    }

    #[inline]
    pub fn set_capabilities(&mut self, bits: u32) {
        self.session.set_capabilities(Capabilities(bits));
    }

    #[inline]
    pub fn stamp(&mut self, at: f64) {
        self.pending_stamp[0] = k::gw_stamp(at.to_bits()).unwrap();
    }

    #[inline]
    pub fn clamped(&self) -> u64 {
        self.clamped
    }

    #[doc(hidden)]
    pub fn take_stamp(&mut self) -> Option<f64> {
        let value = f64::from_bits(k::gw_consume(&mut self.pending_stamp).unwrap());
        (!value.is_nan()).then_some(value)
    }

    #[doc(hidden)]
    pub fn enqueue_deferred<T: 'static>(&mut self, at_ms: f64, data: T, apply: DeferredApply) {
        self.defer(at_ms, Box::new(move |sh| apply(sh, Box::new(data))));
    }

    fn defer(&mut self, at_ms: f64, apply: Deferred) {
        self.queue(
            at_ms,
            Default::default(),
            Default::default(),
            vec![],
            Some(apply),
        );
    }

    fn queue(
        &mut self,
        stamp: f64,
        event: k::WebEvent,
        device: k::WebDevice,
        bytes: Vec<u8>,
        callback: Option<Deferred>,
    ) {
        self.queued.push(Default::default());
        let slot = k::gw_enqueue(
            &mut self.queued,
            stamp.to_bits(),
            &event,
            &device,
            callback.is_some(),
        )
        .unwrap();
        assert_eq!(slot as usize, self.loans.len());
        self.loans.push(Some((bytes, callback)));
        self.session.wake();
    }

    fn drive(&mut self, ticks: u32, began: u64) -> Result<u64, Refusal> {
        let hz = self.session.clock().hz();
        let mut rows = std::mem::take(&mut self.queued);
        let mut slots = std::mem::take(&mut self.loans);
        let mut order = vec![0; rows.len()];
        k::gw_prepare(&rows, &mut vec![0; rows.len()], &mut order).unwrap();
        let mut state = k::WebDrive {
            clamps: self.clamped,
            ..Default::default()
        };
        let mut ack = 0;
        let mut failure = None;
        let result = loop {
            let next = self.session.next_tick();
            let paused = self.session.sim().is_some_and(Sim::is_paused);
            ack = k::gw_drive(
                &mut rows,
                &order,
                &mut state,
                ticks,
                hz,
                began,
                paused,
                next.is_some(),
                next.map_or(0, |t| t.0),
                ack,
            )
            .unwrap();
            let i = state.current as usize;
            let done = match ack {
                0 => break Ok(state.ran),
                3 => break Err(failure.unwrap()),
                2 => self.session.advance(1),
                1 => self
                    .session
                    .input(event::project(rows[i].event, &slots[i].take().unwrap().0)),
                5 => devices::deliver(
                    &mut self.session,
                    rows[i].device,
                    slots[i].take().unwrap().0,
                ),
                4 => (slots[i].take().unwrap().1.unwrap())(&mut self.session),
                _ => unreachable!(),
            };
            if let Err(why) = done {
                failure = Some(why);
                ack = 3;
            } else if ack != 2 {
                ack = 1;
            }
        };
        self.clamped = state.clamps;
        self.queued.resize(rows.len(), Default::default());
        let n = k::gw_suffix(&rows, &mut order, state.consumed, &mut self.queued).unwrap() as usize;
        self.queued.truncate(n);
        self.loans
            .extend(order[..n].iter().map(|&i| slots[i as usize].take()));
        result
    }

    pub fn flush_queued(&mut self) -> Result<(), Refusal> {
        self.drive(0, 0).map(drop)
    }

    fn reset_queue(&mut self, op: u32, ok: bool) {
        let mask = k::gw_reset(op, ok).unwrap();
        if mask & 1 != 0 {
            self.take_stamp();
        }
        if mask & 2 != 0 {
            self.queued.clear();
            self.loans.clear();
        }
    }

    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    pub fn looks<A: core::authoring::Authored>(&mut self, description: u64) -> u32 {
        let result = k::gw_look(&self.bytes).unwrap();
        let done = if result == 0 {
            core::LookPart::decode(&self.bytes)
        } else {
            Err(event::error(result as u32, (result >> 32) as usize, 0))
        }
        .map_err(refusal::decode_error)
        .and_then(|part| self.session.install_look_part::<A>(description, &part));
        self.code(done)
    }

    #[doc(hidden)]
    pub fn shared(&mut self) -> &mut exact_game_session::Session<()> {
        &mut self.session
    }

    #[doc(hidden)]
    pub fn done(&mut self, done: Result<(), exact_game_session::Refusal>) -> u32 {
        self.code(done)
    }

    #[inline]
    pub fn message_bytes(&self) -> &[u8] {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        {
            let slot = k::gw_message_slot(self.session.poisoned(), cfg!(panic = "immediate-abort"))
                .unwrap();
            return if slot == 0 {
                &self.refusal
            } else {
                &self.poison_code
            };
        }
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        self.message.as_bytes()
    }

    #[inline(never)]
    fn code(&mut self, done: Result<(), Refusal>) -> u32 {
        let code = k::gw_status(done.is_err(), self.session.poisoned()).unwrap();
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        match done {
            Ok(()) => self.refusal.clear(),
            Err(refused) => refused.write_into(&mut self.refusal),
        }
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        {
            let refused = done.err();
            self.code = refused.as_ref().map_or("", |r| r.code);
            self.message = refused.map(|r| r.sentence).unwrap_or_default();
        }
        code
    }

    #[inline]
    pub fn allocate(&mut self, len: u32) -> *mut u8 {
        let more = k::gw_reserve(self.bytes.len() as u64, len).unwrap() as usize;
        let done = self.session.healthy().and_then(|()| {
            let reserved = self.bytes.try_reserve(more);
            reserved.map_err(|_| refusal::alloc_failed())
        });
        if self.code(done) != 0 {
            return std::ptr::null_mut();
        }
        self.bytes.resize(len as usize, 0);
        self.bytes.as_mut_ptr()
    }

    #[inline]
    pub fn make<G: WebGame>(&mut self) -> u32 {
        let bytes = &self.bytes;
        let capabilities = self.session.capabilities();
        let done = self.session.make_with(
            || {
                let mut word = [0];
                let end = k::gw_seed(bytes, &mut word).map_err(|_| refusal::alloc_failed())?;
                if end == u32::MAX {
                    return Err(refusal::missing_seed());
                }
                let at = end as usize;
                let seed = word[0];
                let args = bytes[..at].to_vec();
                Ok(Origin::of::<G>(G::identity(), args, seed, G::producers))
            },
            |generation, lifetime| G::renderer(capabilities, generation, lifetime),
        );
        if done.is_ok() {
            self.inspect = G::inspect;
        }
        self.reset_queue(0, done.is_ok());
        self.code(done)
    }

    #[inline]
    pub fn supply(&mut self) -> u32 {
        let bytes = &self.bytes;
        let done = self.session.read(|sim| {
            let source = sim.content().ok_or_else(refusal::no_content);
            source.map(|source| source.add(bytes.as_slice()))
        });
        let done = done.and_then(|d| {
            d.map(|digest| {
                self.output.resize(8, 0);
                k::gw_word(&mut self.output, 0, 8, digest).unwrap();
            })
        });
        self.code(done)
    }

    #[inline]
    pub fn make_supplied<G: WebGame>(&mut self) -> u32 {
        let bytes = &self.bytes;
        let capabilities = self.session.capabilities();
        let done = self.session.make_with(
            || {
                let mut word = [0];
                let end = k::gw_seed(bytes, &mut word).map_err(|_| refusal::alloc_failed())?;
                if end == u32::MAX {
                    return Err(refusal::missing_seed());
                }
                let at = end as usize;
                let seed = word[0];
                let args = bytes[..at].to_vec();
                let identity = G::identity();
                Ok(Origin::supplied::<G>(identity, args, seed, G::producers))
            },
            |generation, lifetime| G::renderer(capabilities, generation, lifetime),
        );
        if done.is_ok() {
            self.inspect = G::inspect;
        }
        self.reset_queue(0, done.is_ok());
        self.code(done)
    }

    fn sized(&mut self, done: Result<[u32; 2], Refusal>) -> u32 {
        let done = done.map(|[w, h]| {
            self.output.resize(8, 0);
            k::gw_size(&mut self.output, w, h).unwrap();
        });
        self.code(done)
    }

    #[inline]
    pub fn attach(&mut self, id: u32, width: f32, height: f32, scale: f32) -> u32 {
        let done = match k::gw_view(id).unwrap() {
            true => self
                .session
                .attach_single(ViewId(id), [width, height], scale),
            _ => self.session.healthy().and(Err(refusal::one_view())),
        };
        self.sized(done)
    }

    #[inline]
    pub fn resize(&mut self, id: u32, width: f32, height: f32, scale: f32) -> u32 {
        let done = self.session.resize(ViewId(id), [width, height], scale);
        self.sized(done)
    }

    #[inline]
    pub fn detach(&mut self, id: u32) -> u32 {
        let done = self
            .session
            .detach(ViewId(id))
            .map(|frame| self.encode(frame, false));
        self.code(done)
    }

    #[inline]
    pub fn input(&mut self) -> u32 {
        let mut stamp = None::<f64>;
        let mut event = None;
        let mut done = Ok(());
        let mut step = 0;
        loop {
            step = k::gw_input(
                step,
                done.is_err(),
                stamp.map_or(f64::NAN.to_bits(), f64::to_bits),
                self.session.sim().is_some(),
            )
            .unwrap();
            match step {
                1 => stamp = self.take_stamp(),
                2 => done = self.session.healthy(),
                3 => {
                    done = event::decode(&self.bytes)
                        .map(|value| event = Some(value))
                        .map_err(|e| refusal::bad_input(refusal::decode_error(e)))
                }
                4 => {
                    self.queue(
                        stamp.unwrap(),
                        event.take().unwrap(),
                        Default::default(),
                        self.bytes.clone(),
                        None,
                    );
                }
                5 => {
                    done = self
                        .session
                        .input(event::project(event.take().unwrap(), &self.bytes))
                }
                6 => return self.code(done),
                _ => unreachable!(),
            }
        }
    }

    #[inline]
    pub fn advance(&mut self, n: u64) -> u32 {
        self.storage_effect(0, n)
    }

    fn storage_effect(&mut self, op: u32, n: u64) -> u32 {
        let mut step = 0;
        let mut done = Ok(());
        let mut content = None;
        let mut save = None;
        loop {
            step = k::gw_effect(op, step, done.is_err()).unwrap();
            match step {
                0 | 12 => return self.code(done),
                1 => done = self.flush_queued(),
                2 => done = self.session.advance(n),
                3 => done = self.session.save().map(|bytes| save = Some(bytes)),
                4 => self.reset_queue(1, false),
                5 => content = Some(self.session.with_content(&self.bytes)),
                6 => done = self.session.load(content.as_deref().unwrap_or(&self.bytes)),
                7 => self.reset_queue(1, true),
                11 => self.output = save.take().unwrap(),
                _ => unreachable!(),
            }
        }
    }

    pub fn live(&mut self, now: f64) -> u32 {
        let (mut step, mut count, mut ran, mut phase) = (0, 0, 0, 0.0);
        let mut time = [0; 2];
        let (mut valid, mut rest) = (false, false);
        let mut done = Ok(());
        let mut turn = None;
        loop {
            step = k::gw_live(step, done.is_err(), valid, !self.queued.is_empty(), count).unwrap();
            match step {
                0 | 10 => return self.code(done),
                1 => done = self.session.healthy(),
                2 => {
                    valid = k::gw_time(now.to_bits(), self.session.seeded(TimeTruncated), &mut time)
                        .unwrap()
                }
                3 => done = self.session.live(time[1]).map(|t| turn = Some(t)),
                4 => {
                    done = self.session.live_due(time[1]).map(|(ticks, p, arriving)| {
                        count = k::gw_due(ticks, arriving).unwrap();
                        phase = p;
                    })
                }
                5 => done = self.drive(count, time[0]).map(|r| ran = r),
                6 => done = self.session.live_turn(ran, phase).map(|t| turn = Some(t)),
                7 => {
                    let waiting = k::gw_waiting(
                        !self.queued.is_empty(),
                        self.session.sim().is_some_and(Sim::is_paused),
                    )
                    .unwrap();
                    rest = self.session.rest(waiting);
                }
                8 => {
                    let t = turn.take().unwrap();
                    let mut bytes = [0; 9];
                    if k::gw_turn(&mut bytes, t.draw, rest, t.phase.to_bits(), t.ticks).unwrap()
                        == u32::MAX
                    {
                        done = Err(refusal::alloc_failed());
                    } else {
                        self.output.clear();
                        self.output.extend(bytes);
                    }
                }
                9 => done = Err(refusal::invalid_time()),
                _ => unreachable!(),
            }
        }
    }

    pub fn clock(&mut self, how: u32) -> u32 {
        let done = self.session.healthy().and_then(|_| {
            let mut step = 0;
            loop {
                step = k::gw_clock(how, step).unwrap();
                match step {
                    1 => self.flush_queued()?,
                    2 => self.session.stop(),
                    3 => self.session.wake(),
                    _ => return Ok(()),
                }
            }
        });
        self.code(done)
    }

    #[inline]
    pub fn reader(&mut self) -> Reader {
        self.session.reader()
    }

    #[inline]
    pub fn take(&mut self, reader: &Reader, f: &mut dyn FnMut(&Sim, Unread<'_>)) -> u32 {
        let done = self.session.take(reader, f);
        self.code(done)
    }
    #[doc(hidden)]
    pub fn seed_delivery(&mut self, seed: DeliverySeed) {
        self.session.seed_delivery(seed);
    }

    #[inline]
    pub fn hold(&mut self) -> u32 {
        let done = self.session.hold();
        self.code(done)
    }

    #[inline]
    pub fn rewind(&mut self) -> u32 {
        self.reset_queue(2, false);
        let done = self.session.rewind();
        self.code(done)
    }

    #[inline]
    pub fn confirm(&mut self) -> u32 {
        let done = self.session.confirm();
        self.code(done)
    }

    #[doc(hidden)]
    pub fn encode(&mut self, frame: Frame, live: bool) {
        if let Err(e) = self.encode_checked(frame, live) {
            self.code(Err(e));
        }
    }

    #[doc(hidden)]
    pub fn encode_checked(&mut self, frame: Frame, live: bool) -> Result<(), Refusal> {
        let mut words = frame::project(&frame);
        let room = words
            .len()
            .checked_mul(8)
            .and_then(|n| n.checked_add(32))
            .ok_or_else(refusal::alloc_failed)?;
        let mut bytes = vec![0; room];
        let result = k::gw_encode(&mut words, &mut bytes, live, cfg!(target_arch = "wasm32"))
            .map_err(|_| refusal::alloc_failed())?;
        if result.length == u32::MAX {
            return Err(refusal::alloc_failed());
        }
        bytes.truncate(result.length as usize);
        self.output = bytes;
        self.frame = result;
        Ok(())
    }

    #[inline]
    pub fn frame(&mut self, id: u32, phase: f32) -> u32 {
        self.frame_effect(4, id, phase, |_, _| Ok(()))
    }

    pub fn frame_with(
        &mut self,
        id: u32,
        phase: f32,
        post: impl FnMut(&mut exact_game_session::Session<()>, &mut Frame) -> Result<(), Refusal>,
    ) -> u32 {
        self.frame_effect(5, id, phase, post)
    }

    fn frame_effect(
        &mut self,
        op: u32,
        id: u32,
        phase: f32,
        mut post: impl FnMut(&mut exact_game_session::Session<()>, &mut Frame) -> Result<(), Refusal>,
    ) -> u32 {
        let mut frame = None;
        let mut done = Ok(());
        let mut step = 0;
        loop {
            step = k::gw_effect(op, step, done.is_err()).unwrap();
            match step {
                0 | 12 => return self.code(done),
                8 => {
                    done = self
                        .session
                        .frame(ViewId(id), phase)
                        .map(|(f, _)| frame = Some(f))
                }
                9 => done = post(&mut self.session, frame.as_mut().unwrap()),
                10 => {
                    done = self.encode_checked(frame.take().unwrap(), cfg!(target_arch = "wasm32"))
                }
                _ => unreachable!(),
            }
        }
    }

    #[inline]
    pub fn report(&mut self, id: u32, phase: f32) -> u32 {
        let done = self.session.report_bytes(ViewId(id), phase);
        let done = done.map(|bytes| self.output = bytes);
        self.code(done)
    }

    #[inline]
    pub fn hash(&mut self) -> u32 {
        let done = self.session.hash();
        let done = done.map(|hash| {
            self.output.resize(16, 0);
            k::gd_hex16(&mut self.output, hash).unwrap();
        });
        self.code(done)
    }

    #[inline]
    pub fn save(&mut self) -> u32 {
        self.storage_effect(1, 0)
    }

    pub fn load(&mut self) -> u32 {
        self.storage_effect(2, 0)
    }
    pub fn load_supplied(&mut self) -> u32 {
        self.storage_effect(3, 0)
    }

    pub fn rebuild(&mut self, generation: u32) -> u32 {
        let done = self.session.rebuild(generation);
        self.code(done)
    }

    #[inline]
    pub fn state(&mut self) -> u32 {
        let inspect = self.inspect;
        let state = |sim: &Sim| {
            let (tick, hash, game) = (sim.tick().0, sim.hash(), inspect(sim));
            let room = u32::try_from(k::gw_extent(game.len() as u64, 128).unwrap())
                .map_err(|_| refusal::alloc_failed())?;
            let mut bytes = vec![0; room as usize];
            let n = k::gw_state(&mut bytes, tick, hash, CAP, game.as_bytes()).unwrap();
            bytes.truncate(n as usize);
            Ok(bytes)
        };
        let unguarded = self.session.seeded(Unguarded);
        let health = unguarded.then(|| self.session.healthy());
        let done = match k::gw_inspection(
            unguarded,
            health.as_ref().is_some_and(Result::is_ok),
            self.session.sim().is_some(),
        )
        .unwrap()
        {
            1 => self.session.read(state).and_then(|result| result),
            2 => state(self.session.sim().unwrap()),
            4 => panic!("made"),
            3 => Err(health.unwrap().unwrap_err()),
            _ => unreachable!(),
        };
        let done = done.map(|text| self.output = text);
        self.code(done)
    }

    pub fn wants_frame(&self, id: u32) -> u32 {
        let draw = self.session.wants_frame(ViewId(id));
        k::gw_wants(draw.is_ok(), draw.unwrap_or(false)).unwrap()
    }
    #[inline]
    pub fn panicked(&self) -> bool {
        self.session.poisoned()
    }

    #[inline]
    pub fn world(&self) -> Option<&Sim> {
        self.session.sim()
    }

    #[inline]
    pub fn next_tick(&self) -> u64 {
        let tick = self.session.next_tick();
        k::gw_next(tick.is_some(), tick.map_or(0, |t| t.0)).unwrap()
    }
    #[inline]
    pub fn arena_len(&self) -> u32 {
        self.frame.arena
    }
    #[inline]
    pub fn staged(&self) -> u32 {
        self.frame.staged
    }
}

#[cfg(exact_architecture)]
#[doc(hidden)]
pub use exact_game_scenario as scenario;

#[doc(hidden)]
pub fn exported(s: &Session) -> k::WebOutput {
    k::gw_public(
        s.frame,
        s.panicked(),
        s.output.as_ptr() as u64,
        s.output.len() as u64,
        s.message_bytes().len() as u64,
    )
    .unwrap()
}
#[doc(hidden)]
pub fn release(s: &Session) -> bool {
    k::gw_release(s.panicked()).unwrap()
}
