#![cfg(not(target_arch = "wasm32"))]
#[link(name = "hosted", kind = "static")]
unsafe extern "C" {}
mod k;
use k::*;
mod slots;
use slots::*;
mod envelope;
mod frame;
#[cfg(feature = "dev-observer")]
mod observer;
mod publications;
pub use exact_game_host;
use exact_game_host::{
    AudioPull, Event, Failed, Format, Frame, FrameAnswer, FrameClock, HostTime, Input, InputQueue,
    Level, Made, Message, Next, Origin, PAUSE_HIDDEN, PAUSE_INTERRUPTED, RecordAnswer, Refusal,
    RegisterBundle, RenderScale, Reply, ViewFacts, WallTime, World, WorldHaptic,
};
use exact_game_render_core::ShaderKeys;
pub use exact_game_session::DeviceEvent;
use exact_game_session::{
    Pad, Session,
    core::{Inbound, InputEvent, InputKind, Insets, Player, Sim, ViewId, data},
};
use exact_gpu_device::{Command, Handle, PresentTarget, Presentation, ReplyBody, Texture};
#[cfg(all(feature = "dev-observer", debug_assertions))]
pub use observer::WorkCounters;
#[cfg(feature = "dev-observer")]
pub use observer::{FrameTimingLog, FrameTimingSample, MAX_TIMING_SAMPLES, TickSample};
pub use publications::Field;
pub use slots::{ABSENCE_TOPIC, POST_TOPIC, VIEW};
use std::{cell::Cell, num::NonZeroU32, sync::Arc};
pub type Post = fn(Origin, &str) -> Result<Inbound, Refusal>;

pub type Absence = fn(u64) -> Inbound;

type RecordFn = Box<dyn FnMut(&mut Session) -> Result<Option<String>, exact_game_session::Refusal>>;

type PressureHook = Box<dyn FnMut(Level, Level, RenderScale)>;

type HapticsFn = Box<dyn FnMut(&mut Session) -> Vec<WorldHaptic>>;
type HapticSink = Box<dyn FnMut(&[WorldHaptic])>;
type SoundSink = Box<dyn FnMut(&mut Session)>;

pub trait FrameOverlay {
    fn on_shaders(
        &mut self,
        _format: Format,
        _generation: u32,
        _keys: Option<&ShaderKeys>,
    ) -> Result<(), Refusal> {
        Ok(())
    }

    fn on_frame(
        &mut self,
        sim: &Sim,
        picture: Handle<Texture>,
        pixels: [u32; 2],
        generation: u32,
        format: Format,
        frame: &mut Frame,
    ) -> Result<(), Refusal>;

    fn on_replies(&mut self, _replies: &[Reply]) {}

    fn wants_continuous_frames(&self) -> bool {
        false
    }

    fn set_os_text_bridge(&mut self, _bridge: std::sync::Arc<dyn exact_game_host::OsTextBridge>) {}
}

pub struct HostedWorld {
    w: Slots,
    life: [u32; 6],
    facts: [f32; 7],
    fifo: [u32; 96],
    session: Session,
    queue: InputQueue<DeviceEvent>,
    bundle: Option<Vec<u8>>,
    pin: [u8; 32],
    post: Option<Post>,
    absence: Option<Absence>,
    record_fn: Option<RecordFn>,
    pressure: Option<PressureHook>,
    produce: Option<HapticsFn>,
    sink: Option<HapticSink>,
    sound: Option<SoundSink>,
    overlay: Option<Box<dyn FrameOverlay>>,
    text: Option<Arc<dyn exact_game_host::OsTextBridge>>,
    audio: Option<Arc<dyn AudioPull>>,
    publications: publications::Publications,
    #[cfg(feature = "dev-observer")]
    dev: observer::Dev,
}
fn err(msg: &str) -> Refusal {
    Refusal(msg.into())
}
fn room(used: usize, extra: usize) -> Result<u32, Refusal> {
    u32::try_from(hw_room(used as u64, extra as u64).unwrap())
        .map_err(|_| err("hosted storage exceeds the 32-bit slice limit"))
}
fn sr(e: exact_game_session::Refusal) -> Refusal {
    Refusal(e.to_string())
}
fn scale(i: u64) -> RenderScale {
    use RenderScale::*;
    [Min, Low, Medium, High, Full][i as usize]
}
fn origin(i: u64) -> Origin {
    use Origin::*;
    [Device, Wake, Tool, App][i as usize]
}
fn format_id(f: Format) -> u32 {
    match f {
        Format::Rgba8Unorm => 0,
        Format::Bgra8Unorm => 2,
        _ => 1,
    }
}
fn command(w: &Slots, post: Option<Post>, text: &str) -> Result<(Origin, Inbound), Refusal> {
    room(0, text.len())?;
    let parts = hw_command(w, text.as_bytes()).unwrap();
    if parts == u64::MAX {
        return Err(err(
            "unsupported post; remove the command or register its handler",
        ));
    }
    let caller = origin(parts >> 32);
    Ok((
        caller,
        post.unwrap()(
            caller,
            &text[usize::try_from(parts & 0xffff_ffff).unwrap()..],
        )?,
    ))
}
impl HostedWorld {
    pub fn new(mut session: Session, bundle: Option<Vec<u8>>) -> Result<Self, Refusal> {
        let mut w = [0; WORLD];
        match hw_init(
            &mut w,
            session.sim().map_or(0, |s| s.world().hz()),
            session.device_bindings().is_some(),
        )
        .unwrap()
        {
            1 => return Err(err("make a healthy session before hosting it")),
            2 => session.devices(Default::default()).map_err(sr)?,
            _ => (),
        }
        Ok(Self {
            w,
            session,
            bundle,
            life: [0; 6],
            facts: [0.; 7],
            fifo: [0; 96],
            pin: [0; 32],
            queue: Default::default(),
            post: None,
            absence: None,
            record_fn: None,
            pressure: None,
            produce: None,
            sink: None,
            sound: None,
            overlay: None,
            text: None,
            audio: None,
            publications: Default::default(),
            #[cfg(feature = "dev-observer")]
            dev: Default::default(),
        })
    }
    fn install(&mut self, id: u32) -> u32 {
        hw_install(&mut self.w, id).unwrap()
    }
    fn enabled(&self, id: u32) -> bool {
        hw_enabled(&self.w, id).unwrap()
    }
    fn hz(&self) -> NonZeroU32 {
        NonZeroU32::new(self.w[HZ] as u32).unwrap()
    }
    fn format(&self) -> Format {
        match self.w[FORMAT] {
            0 => Format::Rgba8Unorm,
            _ => Format::Bgra8Unorm,
        }
    }
    pub fn with_bundle_sha256(mut self, expected: [u8; 32]) -> Self {
        self.install(10);
        self.pin = expected;
        self
    }
    pub fn with_bundle_sha256_hex(self, hex: &str) -> Result<Self, Refusal> {
        let mut pin = [0; 32];
        room(0, hex.len())?;
        match hw_unhex(hex.as_bytes(), &mut pin).unwrap() {
            0 => Ok(self.with_bundle_sha256(pin)),
            1 => Err(err(
                "expected a 64-character hex SHA-256 digest for shader bundle pin",
            )),
            _ => Err(err("invalid hex character in shader bundle SHA-256 pin")),
        }
    }
    pub fn with_posts(mut self, post: Post) -> Self {
        self.install(0);
        self.post = Some(post);
        self
    }
    pub fn with_absence(mut self, f: Absence) -> Self {
        self.install(1);
        self.absence = Some(f);
        self
    }
    pub fn with_record(self, mut f: impl FnMut(&Sim) -> Option<String> + 'static) -> Self {
        self.with_session_record(move |s| s.read(|sim| f(sim)))
    }
    pub fn with_session_record(
        mut self,
        f: impl FnMut(&mut Session) -> Result<Option<String>, exact_game_session::Refusal> + 'static,
    ) -> Self {
        self.install(2);
        self.record_fn = Some(Box::new(f));
        self
    }
    pub fn with_fields(mut self, fields: impl IntoIterator<Item = Field>) -> Self {
        self.publications = publications::Publications::new(fields);
        self
    }
    pub fn session(&self) -> &Session {
        &self.session
    }
    pub fn post_origin(&self) -> Origin {
        origin(self.w[ORIGIN])
    }
    pub fn view_facts(&self) -> Option<ViewFacts> {
        let [x, y, scale, t, r, b, l] = self.facts;
        (self.w[FACTS] != 0).then_some(ViewFacts {
            points: [x, y],
            scale,
            safe: [t, r, b, l],
        })
    }
    pub fn render_scale(&self) -> RenderScale {
        scale(self.w[SCALE])
    }
    pub fn set_render_scale(&mut self, s: RenderScale) {
        hw_scale(&mut self.w, s as u32).unwrap();
    }
    pub fn with_pressure_hook(
        mut self,
        f: impl FnMut(Level, Level, RenderScale) + 'static,
    ) -> Self {
        self.install(3);
        self.pressure = Some(Box::new(f));
        self
    }
    pub fn with_haptics(
        mut self,
        f: impl FnMut(&mut Session) -> Vec<WorldHaptic> + 'static,
    ) -> Self {
        self.install(4);
        self.produce = Some(Box::new(f));
        self
    }
    pub fn set_haptic_sink(&mut self, f: impl FnMut(&[WorldHaptic]) + 'static) {
        self.sink = Some(Box::new(f));
        if self.install(5) == 1 {
            self.flush()
        }
    }
    pub fn with_sound_sink(mut self, f: impl FnMut(&mut Session) + 'static) -> Self {
        self.set_sound_sink(f);
        self
    }
    pub fn set_sound_sink(&mut self, f: impl FnMut(&mut Session) + 'static) {
        self.install(6);
        self.sound = Some(Box::new(f))
    }
    pub fn with_frame_overlay(mut self, mut f: impl FrameOverlay + 'static) -> Self {
        if self.install(7) == 2 {
            f.set_os_text_bridge(self.text.clone().unwrap())
        }
        self.overlay = Some(Box::new(f));
        self
    }
    pub fn set_os_text_bridge(&mut self, b: Arc<dyn exact_game_host::OsTextBridge>) {
        if self.install(8) == 2 {
            self.overlay.as_mut().unwrap().set_os_text_bridge(b.clone())
        }
        self.text = Some(b);
    }
    pub fn with_audio_output(mut self, a: Arc<dyn AudioPull>) -> Self {
        self.install(9);
        self.audio = Some(a);
        self
    }
    pub fn audio_output(&self) -> Option<Arc<dyn AudioPull>> {
        self.audio.clone()
    }
    pub fn push_haptic(&mut self, c: WorldHaptic) {
        hw_push(
            &mut self.w,
            &mut self.fifo,
            c.kind.into(),
            c.intensity.to_bits(),
            c.sharpness.to_bits(),
        )
        .unwrap();
    }
    fn drain(&mut self, flush: bool) -> Vec<WorldHaptic> {
        let n = hw_drain(&mut self.w, flush).unwrap();
        self.fifo
            .chunks_exact(3)
            .take(n as usize)
            .map(|v| WorldHaptic::new(v[0] as u8, f32::from_bits(v[1]), f32::from_bits(v[2])))
            .collect()
    }
    pub fn take_haptics(&mut self) -> Vec<WorldHaptic> {
        self.drain(false)
    }
    fn flush(&mut self) {
        if self.enabled(4) {
            for c in (self.produce.as_mut().unwrap())(&mut self.session) {
                self.push_haptic(c)
            }
        }
        let cues = self.drain(true);
        if !cues.is_empty() {
            (self.sink.as_mut().unwrap())(&cues)
        }
    }
    pub fn internal_pixels(&self) -> Option<[u32; 2]> {
        (self.w[FACTS] != 0).then_some([self.w[WIDTH] as u32, self.w[HEIGHT] as u32])
    }
    pub fn last_absence(&self) -> Option<u64> {
        (self.w[HAS_LAST] != 0).then_some(self.w[LAST])
    }
    fn healthy(&self) -> Result<(), Refusal> {
        if !hw_health(&self.w).unwrap() {
            return Err(err("world is detached; mount a new world"));
        }
        self.session.healthy().map_err(sr)?;
        #[cfg(feature = "dev-observer")]
        if self.dev.too_many {
            return Err(err("hosted storage exceeds the 32-bit slice limit"));
        }
        Ok(())
    }
    fn release(&mut self) -> Result<(), Refusal> {
        self.session.resume_live().map_err(sr)?;
        self.queue.release_devices(|_| true);
        if hw_release(
            &mut self.w,
            self.session.sim().is_some_and(|s| !s.holding().is_empty()),
        )
        .unwrap()
        {
            self.session.wake();
        }
        Ok(())
    }
    fn transition(
        &self,
        event: u32,
        px: [u32; 2],
        scale: f32,
        surface: bool,
    ) -> Result<([u32; 6], u32), Refusal> {
        let mut life = self.life;
        let mut why = [0; 512];
        let action = hw_lifecycle(
            &mut life,
            event,
            px[0],
            px[1],
            scale.to_bits(),
            &mut why,
            surface,
        )
        .unwrap();
        match action {
            1 => Err(err("supply view facts to attach or resize")),
            2 => Err(err(std::str::from_utf8(&why[..life[5] as usize]).unwrap())),
            _ => Ok((life, action)),
        }
    }
    fn resize(&mut self, v: ViewFacts, internal: bool) -> Result<[u32; 2], Refusal> {
        let [x, y] = v.points;
        let [top, right, bottom, left] = v.safe;
        let a = [x, y, v.scale, top, right, bottom, left];
        let mut p = [0; 5];
        let op = hw_view(&self.w, &a, &self.facts, &mut p, internal).unwrap();
        let px = [p[0], p[1]];
        match op {
            3 => return Ok(px),
            4 => return Err(err("bind the device before attaching a view")),
            5 => {
                return Err(err(
                    "supply finite positive view extents and scale, 1 to 8192 pixels per side and nonnegative insets",
                ));
            }
            _ => (),
        }
        let life = if internal {
            self.life
        } else {
            self.transition(op - 1, px, v.scale, true)?.0
        };
        let safe = Insets {
            top,
            right,
            bottom,
            left,
        };
        let factor = f32::from_bits(p[2]);
        let size = if op == 1 {
            self.session
                .attach_with_safe_area(VIEW, v.points, factor, safe)
        } else {
            self.session
                .resize_with_safe_area(VIEW, v.points, factor, safe)
        }
        .map_err(sr)?;
        debug_assert_eq!(size, [p[3], p[4]]);
        hw_attached(&mut self.w, &a, &mut self.facts, size[0], size[1]).unwrap();
        self.life = life;
        Ok(px)
    }
}
impl World<DeviceEvent> for HostedWorld {
    fn shaders(
        &mut self,
        format: Format,
        g: u32,
        register: &mut RegisterBundle<'_>,
    ) -> Result<(), Refusal> {
        self.healthy()?;
        let mut step = 0;
        let mut decoded = None;
        let mut prepared = None;
        loop {
            step = hw_bind(
                &mut self.w,
                &mut self.life,
                format_id(format),
                g,
                self.bundle.is_some(),
                step,
            )
            .unwrap();
            match step {
                0 => return Ok(()),
                1 => {
                    room(0, self.bundle.as_ref().unwrap().len())?;
                    if !hw_pin(self.bundle.as_ref().unwrap(), &self.pin).unwrap() {
                        return Err(err(
                            "shader bundle SHA-256 mismatch; rebake or load the matching bundle",
                        ));
                    }
                }
                2 => {
                    decoded =
                        Some(ShaderKeys::decode(self.bundle.as_ref().unwrap()).map_err(Refusal)?)
                }
                3 => {
                    prepared = Some(
                        self.session
                            .prepare_shader_keys(decoded.as_ref().unwrap().0.clone())
                            .map_err(Refusal)?,
                    )
                }
                4 => register(decoded.as_ref().unwrap().1).map_err(Refusal)?,
                5 => self.session.commit_shader_keys(prepared.take().unwrap()),
                6 => self.session.rebuild_for(g, format).map_err(Refusal)?,
                7 => self.session.set_target_format(format).map_err(Refusal)?,
                8 => self.overlay.as_mut().unwrap().on_shaders(
                    format,
                    g,
                    decoded.as_ref().map(|p| &p.0),
                )?,
                10 => {
                    return Err(err(
                        "unsupported target format; supply RGBA8 or BGRA8 unorm",
                    ));
                }
                11 => {
                    return Err(err(
                        "the target format is the mount's for its lifetime; mount a new world for another",
                    ));
                }
                12 => {
                    return Err(err(
                        "recover the device before binding its shader generation",
                    ));
                }
                _ => {
                    return Err(err(
                        "shader bundle SHA-256 is pinned, but no shader bundle was supplied",
                    ));
                }
            }
        }
    }
    fn view(&mut self, v: ViewFacts) -> Result<[u32; 2], Refusal> {
        self.healthy()?;
        self.resize(v, false)
    }
    fn admit(&mut self, i: Input<'_, DeviceEvent>) -> Result<(), Refusal> {
        self.enqueue(i)
    }
    fn frame(&mut self, c: FrameClock, out: &mut Frame) -> Result<FrameAnswer, Failed> {
        self.run(c, out)
    }
    fn record(&mut self, out: &mut String) -> Result<RecordAnswer, Refusal> {
        self.healthy()?;
        if !self.enabled(2) {
            return self.publications.poll(&mut self.session, out);
        }
        let value = (self.record_fn.as_mut().unwrap())(&mut self.session).map_err(sr)?;
        match hw_custom(
            &mut self.w,
            value.is_some(),
            value.as_ref().map_or(0, |v| v.len() as u64),
        )
        .unwrap()
        {
            0 => Ok(Default::default()),
            1 => {
                *out = value.unwrap();
                Ok(RecordAnswer {
                    sequence: Some(self.w[CUSTOM]),
                    refused: vec![],
                })
            }
            2 => Err(err("surface record exceeds MAX_RECORD_BYTES")),
            3 => panic!("attempt to add with overflow"),
            _ => unreachable!(),
        }
    }
    fn state(&mut self, e: Event, at: WallTime) -> Result<(), Refusal> {
        self.healthy()?;
        let id = match e {
            Event::Attach(..) => 0,
            Event::Resize(..) => 1,
            Event::Rest => 2,
            Event::Wake => 3,
            Event::Hide => 4,
            Event::Show => 5,
            Event::Interrupt => 6,
            Event::Restore => 7,
            Event::Lose => 8,
            Event::Recover => 9,
            Event::Capture => 10,
            Event::Detach => 11,
        };
        let (life, action) = self.transition(id, [0; 2], 0., false)?;
        if action == 3 {
            self.release()?
        }
        let effects = hw_state(&mut self.w, life[0], id, at.0).unwrap();
        if effects & 16 != 0 {
            let a = self.audio.as_ref().unwrap();
            a.set_pause_bit(PAUSE_HIDDEN, effects & 1 != 0);
            a.set_pause_bit(PAUSE_INTERRUPTED, effects & 2 != 0);
        }
        if effects & 4 != 0 {
            self.session.wake();
        }
        if effects & 8 != 0 {
            self.publications.whole();
        }
        self.life = life;
        Ok(())
    }
    fn pressure(&mut self, m: Level, t: Level) {
        if hw_pressure(&mut self.w, m as u32, t as u32).unwrap() {
            let s = self.render_scale();
            (self.pressure.as_mut().unwrap())(m, t, s)
        }
    }
    fn replies(&mut self, replies: &[Reply]) {
        if self.enabled(7) {
            self.overlay.as_mut().unwrap().on_replies(replies)
        }
        for r in replies {
            hw_reply(
                &mut self.w,
                r.generation,
                r.body.presentation_outcome() == Some(Presentation::PresentSkipped),
                matches!(r.body, ReplyBody::Fault { .. }),
            )
            .unwrap();
        }
    }
    fn save(&mut self, at: WallTime) -> Result<Vec<u8>, Refusal> {
        self.capture(at)
    }
}
