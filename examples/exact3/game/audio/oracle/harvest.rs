// Compile twice against the unchanged crate and against the forwarding
// overlay. The test executables use this observer as exact_game_audio.
// A buffered stream per test makes the real allocation counter meaningful.
use exact_game_core::{data::Hasher, Tick};
pub use reference::*;
use std::{
    cell::{Cell, RefCell},
    fs::OpenOptions,
    io::{BufWriter, Write},
    ops::Range,
};

thread_local! {
    static NEXT:Cell<u32>=const {Cell::new(0)};
    static TRACE:RefCell<BufWriter<std::fs::File>>=RefCell::new({
        let path=std::env::var("GA_TRACE").unwrap();
        let file=OpenOptions::new().append(true).create(true).open(path).unwrap();
        let mut out=BufWriter::with_capacity(65536,file);
        writeln!(out,"case {}",std::thread::current().name().unwrap_or("main")).unwrap();
        out
    });
}
fn log(args: std::fmt::Arguments) {
    TRACE.with(|t| {
        let mut w = t.borrow_mut();
        w.write_fmt(args).unwrap();
        w.write_all(b"\n").unwrap();
    });
}
fn result(r: &Result<(), Refused>) {
    match r {
        Ok(()) => log(format_args!("ok")),
        Err(e) => log(format_args!("refused {} {}", e.code(), e)),
    }
}
pub struct Mixer(u32, reference::Mixer);
impl Mixer {
    fn create(rate: u32, a: &Audio, plain: bool, fault: Option<Fault>) -> Self {
        let id = NEXT.with(|n| n.replace(n.get() + 1));
        log(format_args!(
            "new {id} {rate} {plain} {fault:?} {:?}",
            a.encode()
        ));
        Self(
            id,
            match fault {
                Some(f) => reference::Mixer::seeded(rate, &a.0, f),
                None if plain => reference::Mixer::plain(rate, &a.0),
                _ => reference::Mixer::new(rate, &a.0),
            },
        )
    }
    pub fn new(rate: u32, a: &Audio) -> Self {
        Self::create(rate, a, false, None)
    }
    pub fn seeded(rate: u32, a: &Audio, f: Fault) -> Self {
        Self::create(rate, a, false, Some(f))
    }
    pub fn plain(rate: u32, a: &Audio) -> Self {
        Self::create(rate, a, true, None)
    }
    pub fn push(&mut self, batch: &Batch) -> Result<(), Refused> {
        log(format_args!("push {} {:?}", self.0, batch));
        let r = self.1.push(batch);
        result(&r);
        log(format_args!("queued {}", self.1.queued()));
        r
    }
    pub fn shift(&mut self, frames: i64) -> Result<(), Refused> {
        log(format_args!("shift {} {frames}", self.0));
        let r = self.1.shift(frames);
        result(&r);
        r
    }
    pub fn frames_mixed(&self) -> u64 {
        self.1.frames_mixed()
    }
    pub fn filter_reads(&self) -> u64 {
        self.1.filter_reads()
    }
    pub fn queued(&self) -> usize {
        self.1.queued()
    }
    pub fn make_room(&mut self, c: usize, t: usize, f: usize, r: &mut Rendered) {
        self.1.make_room(c, t, f, r)
    }
    pub fn render(
        &mut self,
        ticks: Range<Tick>,
        hz: u32,
        out: &mut Rendered,
    ) -> Result<(), Refused> {
        log(format_args!(
            "render {} {} {} {hz}",
            self.0, ticks.start.0, ticks.end.0
        ));
        let r = self.1.render(ticks, hz, out);
        result(&r);
        let mut h = Hasher::new();
        for x in &out.samples {
            h.u64(x.to_bits() as u64);
        }
        log(format_args!(
            "output {} {} {} {} {:x} {} {} {} {} {:?} {:?} {:?} {:?}",
            out.rate,
            out.first,
            out.samples.len(),
            out.repeated,
            h.finish(),
            self.1.queued(),
            self.frames_mixed(),
            self.filter_reads(),
            out.sounds.len(),
            out.sounds,
            out.levels,
            out.dropped,
            out.late
        ));
        r
    }
}

// Cases that stop at the host boundary need observations too. A decode
// records the exact wire bytes including malformed tails. Successful
// banks use their canonical encoding so private storage does not leak.
use exact_game_core::{data::DecodeError, Entity, Looks, Outbound, Read, Revision};
pub fn decode(bytes: &[u8]) -> Result<Batch, DecodeError> {
    let r = reference::decode(bytes);
    log(format_args!("decode {bytes:?} {r:?}"));
    r
}
pub fn decode_seeded(bytes: &[u8], seed: Fault) -> Result<Batch, DecodeError> {
    let r = reference::decode_seeded(bytes, seed);
    log(format_args!("decode {seed:?} {bytes:?} {r:?}"));
    r
}
pub fn decode_into(bytes: &[u8], batch: &mut Batch) -> Result<(), DecodeError> {
    let r = reference::decode_into(bytes, batch);
    log(format_args!("decode_into {bytes:?} {r:?} {batch:?}"));
    r
}
#[derive(Clone, Default)]
pub struct Audio(reference::Audio);
impl Audio {
    pub fn new() -> Self {
        Self(reference::Audio::new())
    }
    pub fn bus(self, n: &str) -> Self {
        Self(self.0.bus(n))
    }
    pub fn sound(self, n: &str, s: Source) -> Self {
        Self(self.0.sound(n, s))
    }
    pub fn filter(self, n: &str, f: Filter) -> Self {
        Self(self.0.filter(n, f))
    }
    pub fn distance(self, n: &str, d: Distance) -> Self {
        Self(self.0.distance(n, d))
    }
    pub fn sound_name(&self, id: SoundId) -> Option<&str> {
        self.0.sound_name(id)
    }
    pub fn buses(&self) -> impl Iterator<Item = (BusId, &str)> {
        self.0.buses()
    }
    pub fn sounds(&self) -> impl Iterator<Item = (SoundId, &str)> {
        self.0.sounds()
    }
    pub fn encode(&self) -> Vec<u8> {
        self.0.encode()
    }
    fn observed(bytes: &[u8], r: Result<reference::Audio, Refused>) -> Result<Self, Refused> {
        match &r {
            Ok(a) => log(format_args!("bank {bytes:?} {:?}", a.encode())),
            Err(e) => log(format_args!("bank {bytes:?} {} {e}", e.code())),
        };
        r.map(Self)
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Refused> {
        Self::observed(bytes, reference::Audio::decode(bytes))
    }
    pub fn decode_plain(bytes: &[u8]) -> Result<Self, Refused> {
        Self::observed(bytes, reference::Audio::decode_plain(bytes))
    }
    pub fn decode_seeded(bytes: &[u8], f: Fault) -> Result<Self, Refused> {
        Self::observed(bytes, reference::Audio::decode_seeded(bytes, f))
    }
}
pub struct Commands;
impl Commands {
    pub fn from_delivery<'a>(d: impl IntoIterator<Item = &'a Outbound>) -> Vec<AudioCommand> {
        let result = reference::Commands::from_delivery(d);
        log(format_args!("delivery {result:?}"));
        result
    }
    pub fn from_looks(l: &Looks, s: u64, r: &Read) -> Vec<AudioCommand> {
        let result = reference::Commands::from_looks(l, s, r);
        log(format_args!("looks {s} {result:?}"));
        result
    }
    pub fn from_poses(l: &Looks, s: Revision, r: &Read, p: &[Entity]) -> Vec<AudioCommand> {
        let result = reference::Commands::from_poses(l, s, r, p);
        log(format_args!("poses {s:?} {p:?} {result:?}"));
        result
    }
    pub fn seeded(
        a: (&Looks, u64, &Read),
        b: (Revision, &[Entity]),
        f: Option<Fault>,
    ) -> (Vec<AudioCommand>, [u64; 2]) {
        let result = reference::Commands::seeded(a, b, f);
        log(format_args!("changes {f:?} {result:?}"));
        result
    }
}
