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
                Some(f) => reference::Mixer::seeded(rate, a, f),
                None if plain => reference::Mixer::plain(rate, a),
                _ => reference::Mixer::new(rate, a),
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
