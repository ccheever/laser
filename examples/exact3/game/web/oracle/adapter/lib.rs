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
mod exports;
#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
mod reload;
#[cfg(not(target_arch = "wasm32"))]
pub mod schema;
pub use bridge::{bridge_holding, bridge_messages, Bridge, HostRecord};
#[cfg(any(target_arch = "wasm32", test))]
#[doc(hidden)]
pub mod panic;

use core::{data, Game, Identity, InputEvent, Sim, ViewId};
use exact_game_session::Seed::{TimeTruncated, Unguarded};
pub use exact_game_session::{core, Entry, Reader, Renderer, Unread, KEPT};
use exact_game_session::{refusal, Origin, Refusal, CAP};
pub use exact_game_session::{DeliverySeed, Seed};
pub use exact_gpu_device::Capabilities;
use exact_gpu_device::{Command, Frame};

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
enum QueuedKind {
    Input(InputEvent),
    Deferred(Deferred),
}
struct Queued {
    at_ms: f64,
    kind: QueuedKind,
}

pub struct Session {
    pub bytes: Vec<u8>,
    pub output: Vec<u8>,
    pub message: String,

    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    pub code: &'static str,
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    refusal: Vec<u8>,
    session: exact_game_session::Session<()>,
    inspect: fn(&Sim) -> String,
    arena: u32,
    staged: bool,
    pending_stamp: [u64; 1],
    queued: Vec<Queued>,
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
            session: exact_game_session::Session::new_single(generation, identity),
            inspect: |_| "{}".into(),
            arena: 0,
            staged: false,
            pending_stamp: [f64::NAN.to_bits()],
            queued: vec![],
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
        self.queued.push(Queued {
            at_ms,
            kind: QueuedKind::Deferred(apply),
        });
        self.session.wake();
    }

    fn deliver_item(&mut self, kind: QueuedKind) -> Result<(), Refusal> {
        match kind {
            QueuedKind::Input(mut event) => {
                if let Some(next) = self.session.next_tick() {
                    event.at = next;
                }
                self.session.input(event)
            }
            QueuedKind::Deferred(apply) => apply(&mut self.session),
        }
    }

    fn drive(&mut self, ticks: u32, began: u64) -> Result<u64, Refusal> {
        let hz = self.session.clock().hz();
        let times: Vec<_> = self.queued.iter().map(|q| q.at_ms.to_bits()).collect();
        let mut order = vec![0; times.len()];
        k::gw_order(&times, &mut order).unwrap();
        let mut slots: Vec<_> = std::mem::take(&mut self.queued)
            .into_iter()
            .map(Some)
            .collect();
        let mut state = [0, 0, self.clamped];
        let mut ack = 0;
        let result = loop {
            let item = order.get(state[1] as usize).copied();
            let stamp = item.map_or(0, |i| times[i as usize]);
            let paused = self.session.sim().is_some_and(Sim::is_paused);
            ack = k::gw_dispatch(
                &mut state,
                ticks,
                hz,
                began,
                stamp,
                item.is_some(),
                paused,
                ack,
            )
            .unwrap();
            let done = match ack {
                0 => break Ok(state[0]),
                1 => self.deliver_item(slots[item.unwrap() as usize].take().unwrap().kind),
                2 => self.session.advance(1),
                _ => unreachable!(),
            };
            if let Err(why) = done {
                break Err(why);
            }
        };
        self.clamped = state[2];
        self.queued.extend(
            order[state[1] as usize..]
                .iter()
                .map(|&i| slots[i as usize].take().unwrap()),
        );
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
        }
    }

    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    pub fn looks<A: core::authoring::Authored>(&mut self, description: u64) -> u32 {
        let done = core::LookPart::decode(&self.bytes)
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
        if self.session.poisoned() {
            return [&b"E0001"[..], b"E0003"][usize::from(cfg!(panic = "immediate-abort"))];
        }
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        return &self.refusal;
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
                let end = k::gw_seed(bytes, &mut word).unwrap();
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
                let end = k::gw_seed(bytes, &mut word).unwrap();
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
        let stamp = self.take_stamp();
        let event = self.session.healthy().and_then(|()| {
            let event = data::decode::<InputEvent>(&self.bytes);
            event.map_err(|e| refusal::bad_input(refusal::decode_error(e)))
        });
        let done = event.and_then(|event| match stamp {
            Some(at_ms) if k::gw_admit(at_ms.to_bits(), self.session.sim().is_some()).unwrap() => {
                self.queued.push(Queued {
                    at_ms,
                    kind: QueuedKind::Input(event),
                });
                self.session.wake();
                Ok(())
            }
            _ => self.session.input(event),
        });
        self.code(done)
    }

    #[inline]
    pub fn advance(&mut self, n: u64) -> u32 {
        let done = self.flush_queued().and_then(|()| self.session.advance(n));
        self.code(done)
    }

    #[inline]
    pub fn live(&mut self, now: f64) -> u32 {
        let done = self.session.healthy().and_then(|_| {
            let mut time = [0; 2];
            if !k::gw_time(now.to_bits(), self.session.seeded(TimeTruncated), &mut time).unwrap() {
                return Err(refusal::invalid_time());
            }
            let turn = if self.queued.is_empty() {
                self.session.live(time[1])?
            } else {
                let (ticks, phase, arriving) = self.session.live_due(time[1])?;
                let count = k::gw_due(ticks, arriving).unwrap();
                let ran = if count == 0 {
                    0
                } else {
                    self.drive(count, time[0])?
                };
                self.session.live_turn(ran, phase)?
            };
            let waiting = k::gw_waiting(
                !self.queued.is_empty(),
                self.session.sim().is_some_and(Sim::is_paused),
            )
            .unwrap();
            let rest = self.session.rest(waiting);
            self.output.resize(9, 0);
            k::gw_turn(
                &mut self.output,
                turn.draw,
                rest,
                turn.phase.to_bits(),
                turn.ticks,
            )
            .unwrap();
            Ok(())
        });
        self.code(done)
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
        use Command::*;
        self.arena = frame.bytes.len() as u32;
        let tags: Vec<u8> = frame
            .commands
            .iter()
            .map(|cmd| match cmd {
                CreateBuffer { .. } => 0,
                CreateTexture { .. } => 1,
                CreateTextureView { .. } => 2,
                CreateSampler { .. } => 3,
                CreateShaderModule { .. } => 4,
                CreateBindGroupLayout { .. } => 5,
                CreateBindGroup { .. } => 6,
                CreatePipelineLayout { .. } => 7,
                CreateRenderPipeline { .. } => 8,
                Destroy { .. } => 9,
                WriteBuffer { .. } => 10,
                WriteTexture { .. } => 11,
                BeginRenderPass { .. } => 12,
                SetPipeline { .. } => 13,
                SetBindGroup { .. } => 14,
                SetVertexBuffer { .. } => 15,
                SetIndexBuffer { .. } => 16,
                SetViewport { .. } => 17,
                SetScissor { .. } => 18,
                Draw { .. } => 19,
                DrawIndexed { .. } => 20,
                DrawIndirect { .. } => 21,
                DrawIndexedIndirect { .. } => 22,
                EndRenderPass { .. } => 23,
                ReadTexture { .. } => 24,
                Present { .. } => 25,
                CreateMipTexture { .. } => 26,
                WriteTextureMip { .. } => 27,
                #[cfg(not(target_arch = "wasm32"))]
                CreateBakedShaderModule { .. } => 28,
                SetBlendConstant { .. } => 29,
                CopyTexture { .. } => 30,
                CreateComputePipeline { .. } => 31,
                BeginComputePass { .. } => 32,
                SetComputePipeline { .. } => 33,
                SetComputeBindGroup { .. } => 34,
                DispatchWorkgroups { .. } => 35,
                DispatchWorkgroupsIndirect { .. } => 36,
                EndComputePass { .. } => 37,
                ReadBuffer { .. } => 38,
                CreateTextureViewMip { .. } => 39,
                CreateAnisotropicSampler { .. } => 40,
            })
            .collect();
        self.staged = k::gw_stage(&tags).unwrap();
        if live {
            frame.encode_live(&mut self.output);
        } else {
            self.output = exact_gpu_device::encode(&frame);
        }
    }

    #[inline]
    pub fn frame(&mut self, id: u32, phase: f32) -> u32 {
        let done = self.session.frame(ViewId(id), phase);
        let done = done.map(|(frame, _)| self.encode(frame, cfg!(target_arch = "wasm32")));
        self.code(done)
    }

    #[inline]
    pub fn frame_with(
        &mut self,
        id: u32,
        phase: f32,
        mut post: impl FnMut(&mut exact_game_session::Session<()>, &mut Frame) -> Result<(), Refusal>,
    ) -> u32 {
        let done = self
            .session
            .frame(ViewId(id), phase)
            .and_then(|(mut frame, _)| {
                post(&mut self.session, &mut frame)?;
                Ok(frame)
            });
        let done = done.map(|frame| self.encode(frame, cfg!(target_arch = "wasm32")));
        self.code(done)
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
        let done = self
            .flush_queued()
            .and_then(|()| self.session.save())
            .map(|bytes| self.output = bytes);
        self.code(done)
    }

    #[inline]
    pub fn load(&mut self) -> u32 {
        self.reset_queue(1, false);
        let done = self.session.load(&self.bytes);
        self.finish_load(done)
    }

    #[inline]
    pub fn load_supplied(&mut self) -> u32 {
        self.reset_queue(1, false);
        let with = self.session.with_content(&self.bytes);
        let done = self.session.load(&with);
        self.finish_load(done)
    }

    // A refused load leaves the old world waiting for its queued releases.
    #[inline]
    fn finish_load(&mut self, done: Result<(), Refusal>) -> u32 {
        let status = self.code(done);
        self.reset_queue(1, status == 0);
        status
    }

    #[inline]
    pub fn rebuild(&mut self, generation: u32) -> u32 {
        let done = self.session.rebuild(generation);
        self.code(done)
    }

    #[inline]
    pub fn state(&mut self) -> u32 {
        let inspect = self.inspect;
        let state = |sim: &Sim| {
            let (tick, hash, game) = (sim.tick().0, sim.hash(), inspect(sim));
            let mut bytes = vec![0; game.len() + 128];
            let n = k::gw_state(&mut bytes, tick, hash, CAP, game.as_bytes()).unwrap();
            bytes.truncate(n as usize);
            bytes
        };
        let done = match self.session.seeded(Unguarded) {
            true => self
                .session
                .healthy()
                .map(|()| state(self.session.sim().expect("made"))),
            false => self.session.read(state),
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
        self.arena
    }
    #[inline]
    pub fn staged(&self) -> u32 {
        self.staged as u32
    }
}

#[cfg(exact_architecture)]
#[doc(hidden)]
pub use exact_game_scenario as scenario;

#[doc(hidden)]
pub fn visible(s: &Session, v: u64) -> u64 {
    k::gw_visible(s.panicked(), v).unwrap()
}
#[doc(hidden)]
pub fn release(s: &Session) -> bool {
    k::gw_release(s.panicked()).unwrap()
}
