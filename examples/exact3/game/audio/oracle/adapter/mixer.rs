use crate::{k, refusal, rows, Audio, Batch, BusId, Fault, Refused, SoundId, VoiceKey};
use exact_game_core::{CueKey, Tick};
use std::{collections::TryReserveError, ops::Range};

fn error(code: u32, e: &[u64]) -> Refused {
    if code == 999 {
        panic!("seeded allocation or clock failure")
    }
    refusal::made(code, e, "")
}
fn returned(code: u32, e: &[u64]) -> Result<(), Refused> {
    if code == 0 {
        Ok(())
    } else {
        Err(error(code, e))
    }
}
fn room(nb: usize, commands: usize, ticks: usize, frames: usize) -> Option<[usize; 9]> {
    let mut r = [0; 9];
    let status = k::ga_room(
        nb.try_into().unwrap(),
        commands.try_into().unwrap(),
        ticks.try_into().unwrap(),
        frames.try_into().unwrap(),
        &mut r,
    )
    .unwrap();
    (status == 9).then(|| r.map(|x| x.try_into().unwrap()))
}
pub struct Mixer {
    m: Vec<u64>,
    bank: Audio,
    q: Vec<u64>,
    incoming: Vec<u64>,
    scratch: Vec<f32>,
    report: Vec<u64>,
    levels: Vec<u64>,
    spare: Rendered,
}
fn reserve<T>(v: &mut Vec<T>, n: usize) -> Result<(), TryReserveError> {
    v.clear();
    v.try_reserve_exact(n)
}
fn buffers(out: &mut Rendered, sizes: [usize; 9], render: bool) -> Result<(), TryReserveError> {
    // make_room reserves additional capacity without erasing a previously
    // published Rendered. Only the private render target is reset.
    if render {
        out.samples.clear();
        out.sounds.clear();
        out.late.clear();
        out.dropped.clear();
    }
    out.samples.try_reserve_exact(sizes[3])?;
    out.levels.resize_with(sizes[7], || (BusId::MASTER, vec![]));
    for (_, l) in &mut out.levels {
        if render {
            l.clear();
        }
        l.try_reserve_exact(sizes[8])?;
    }
    let n = sizes[6];
    out.sounds.try_reserve_exact(n)?;
    out.late.try_reserve_exact(n)?;
    out.dropped.try_reserve_exact(n)
}
impl Mixer {
    pub fn new(rate: u32, audio: &Audio) -> Self {
        Self::make(rate, audio, 0, false)
    }
    pub fn plain(rate: u32, audio: &Audio) -> Self {
        Self::make(rate, audio, 0, true)
    }
    #[cfg(debug_assertions)]
    pub fn seeded(rate: u32, audio: &Audio, seed: Fault) -> Self {
        Self::make(rate, audio, seed as u32 + 1, false)
    }
    fn make(rate: u32, audio: &Audio, seed: u32, plain: bool) -> Self {
        let sizes = room(audio.buses.len() / 24, 0, 0, 0).expect("mixer storage exceeds K slice");
        let mut m = vec![0; sizes[0]];
        let mut e = [0; 7];
        let code = k::ga_mixer(
            &mut m,
            &audio.buses,
            &audio.sounds,
            rate,
            seed,
            plain,
            &mut e,
        )
        .unwrap();
        if code != 0 {
            refusal::raise(error(code, &e))
        }
        k::ga_profile(&mut m, cfg!(debug_assertions)).unwrap();
        Self {
            m,
            bank: audio.clone(),
            q: vec![],
            incoming: vec![],
            scratch: vec![0.; sizes[1]],
            report: vec![],
            levels: vec![],
            spare: Rendered::default(),
        }
    }
    pub fn queued(&self) -> usize {
        usize::try_from(k::ga_count(&self.m, 0).unwrap()).unwrap()
    }
    pub fn frames_mixed(&self) -> u64 {
        k::ga_count(&self.m, 1).unwrap()
    }
    pub fn filter_reads(&self) -> u64 {
        k::ga_count(&self.m, 2).unwrap()
    }
    pub fn shift(&mut self, frames: i64) -> Result<(), Refused> {
        returned(k::ga_shift(&mut self.m, frames).unwrap(), &[0; 7])
    }
    pub fn push(&mut self, b: &Batch) -> Result<(), Refused> {
        let need =
            u32::try_from(k::ga_queue_room(&self.m, b.commands.len().try_into().unwrap()).unwrap())
                .expect("audio queue exceeds K slice") as usize;
        self.incoming.clear();
        for c in &b.commands {
            self.incoming.extend(rows::row(c))
        }
        if self.q.len() < need {
            self.q.resize(need, 0)
        }
        let mut e = [0; 7];
        let status = k::ga_push(
            &mut self.m,
            &self.bank.sounds,
            &self.incoming,
            &mut self.q,
            b.history,
            b.first,
            b.rate as _,
            b.hz as _,
            &mut e,
        )
        .unwrap();
        returned(status, &e)
    }
    pub fn make_room(
        &mut self,
        commands: usize,
        ticks: usize,
        frames: usize,
        spare: &mut Rendered,
    ) {
        let nb = usize::try_from(self.m[28]).unwrap();
        let sizes = room(nb, commands, ticks, frames).expect("mixer storage exceeds K slice");
        if self.q.len() < sizes[2] {
            self.q.resize(sizes[2], 0)
        }
        reserve(&mut self.incoming, sizes[2]).unwrap();
        reserve(&mut self.levels, sizes[4]).unwrap();
        reserve(&mut self.report, sizes[5]).unwrap();
        buffers(&mut self.spare, sizes, false).unwrap();
        buffers(spare, sizes, false).unwrap();
    }
    pub fn render(
        &mut self,
        ticks: Range<Tick>,
        hz: u32,
        out: &mut Rendered,
    ) -> Result<(), Refused> {
        self.run(ticks, hz, out, true)
    }
    pub fn render_unclamped(
        &mut self,
        ticks: Range<Tick>,
        hz: u32,
        out: &mut Rendered,
    ) -> Result<(), Refused> {
        self.run(ticks, hz, out, false)
    }
    fn run(
        &mut self,
        ticks: Range<Tick>,
        hz: u32,
        out: &mut Rendered,
        clamp: bool,
    ) -> Result<(), Refused> {
        let mut info = [0; 8];
        let end = ticks.end.0;
        let code = k::ga_reserve(&mut self.m, ticks.start.0, end, hz, &mut info).unwrap();
        returned(code, &info)?;
        let (frames, n, queued, nb) = (
            usize::try_from(info[0]).unwrap(),
            usize::try_from(info[3]).unwrap(),
            usize::try_from(info[4]).unwrap(),
            usize::try_from(info[7]).unwrap(),
        );
        let Some(sizes) = room(nb, queued, n, frames) else {
            return Err(error(k::ga_alloc_failure(&mut self.m, end).unwrap(), &info));
        };
        let r = &mut self.spare;
        let ready = buffers(r, sizes, true)
            .and_then(|_| reserve(&mut self.levels, sizes[4]))
            .and_then(|_| reserve(&mut self.report, sizes[5]))
            .is_ok();
        if ready {
            if info[6] != 0 {
                std::hint::black_box(vec![0u8; usize::try_from(info[6]).unwrap()]);
            }
            r.samples.resize(sizes[3], 0.);
            self.levels.resize(sizes[4], 0);
            self.report.resize(sizes[5], 0);
        }
        let mut h = [0; 9];
        let status = k::ga_render_finish(
            &mut self.m,
            &self.bank.sounds,
            &self.q,
            &self.bank.data,
            &mut self.report,
            &mut self.scratch,
            &mut r.samples,
            &mut self.levels,
            end,
            clamp,
            ready,
            &mut h,
        )
        .unwrap();
        returned(status, &info)?;
        r.rate = h[0] as _;
        r.ticks = Tick(h[1])..Tick(h[2]);
        r.first = h[3];
        r.repeated = h[4].try_into().unwrap();
        let nb = usize::try_from(h[5]).unwrap();
        for (i, (id, l)) in r.levels.iter_mut().enumerate() {
            *id = BusId(self.bank.buses[i * 24]);
            for tick in self.levels.chunks_exact(nb * 4) {
                let w = &tick[4 * i..];
                l.push(Level {
                    peak: rows::f(w[0]),
                    rms: rows::f(w[1]),
                    clipped: w[2].try_into().unwrap(),
                    silent: w[3] != 0,
                });
            }
        }
        for w in self.report.chunks_exact(20).take(h[6].try_into().unwrap()) {
            r.sounds.push(Span {
                key: rows::key(w),
                sound: SoundId(w[6]),
                bus: BusId(w[7]),
                onset: w[8],
                from: w[9],
                end: (w[10] != 0).then_some(w[11]),
            });
        }
        for w in self.report.chunks_exact(20).take(h[7].try_into().unwrap()) {
            r.dropped.push(rows::key(&w[12..]));
        }
        for w in self.report.chunks_exact(20).take(h[8].try_into().unwrap()) {
            r.late.push(Late {
                sequence: w[18],
                by: w[19],
            });
        }
        std::mem::swap(out, r);
        Ok(())
    }
}
