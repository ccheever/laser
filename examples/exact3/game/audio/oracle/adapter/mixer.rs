use crate::{k, refusal, rows, Audio, Batch, BusId, Fault, Refused, SoundId, VoiceKey};
use exact_game_core::{CueKey, Tick};
use std::{collections::TryReserveError, ops::Range};

fn error(code: u32, e: &[u64]) -> Refused {
    use refusal::*;
    let (a, b, c) = (e[0], e[1], e[2]);
    match code {
        451 => batch_rate(a as _, b as _),
        452 => batch_tick_rate(a as _),
        453 => batch_not_begun(a),
        454 => batch_older(a, b),
        455 => batch_rate_changed(a, b as _, c as _),
        456 => batch_missing(a, b),
        457 => command(e[4], e[5], error(e[3] as _, e)),
        458 => offset_past(a, b as _),
        459 => history_not_first(),
        462 => voice_unbounded(a),
        463 => unknown_bus(a),
        464 => unknown_sound(a),
        465 => place_not_finite(),
        466 => no_history(),
        467 => render_rate(a as _, b as _),
        468 => render_from(a, b, c),
        469 => render_size(a, b, c),
        470 => render_alloc(a),
        471 => shift_short(),
        482 => no_rate(),
        483 => listener_not_finite(),
        484 => shot_stuck(a, b as _),
        486 => sound_heard_plain(a),
        999 => panic!("seeded allocation or clock failure"),
        _ => panic!("unexpected mixer status {code}"),
    }
}
fn returned(code: u32, e: &[u64]) -> Result<(), Refused> {
    if code == 0 {
        Ok(())
    } else {
        Err(error(code, e))
    }
}
fn room(nb: usize, commands: usize, ticks: usize, frames: usize) -> [usize; 6] {
    let mut r = [0; 6];
    k::ga_room(
        nb.try_into().unwrap(),
        commands.try_into().unwrap(),
        ticks.try_into().unwrap(),
        frames.try_into().unwrap(),
        &mut r,
    )
    .unwrap();
    r.map(|x| x.try_into().unwrap())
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
fn buffers(
    out: &mut Rendered,
    sizes: [usize; 6],
    ticks: usize,
    buses: usize,
) -> Result<(), TryReserveError> {
    reserve(&mut out.samples, sizes[3])?;
    out.levels.resize_with(buses, || (BusId::MASTER, vec![]));
    for (_, l) in &mut out.levels {
        reserve(l, ticks)?;
    }
    let n = sizes[5] / 20;
    reserve(&mut out.sounds, n)?;
    reserve(&mut out.late, n)?;
    reserve(&mut out.dropped, n)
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
        let sizes = room(audio.buses.len() / 24, 0, 0, 0);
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
        k::ga_count(&self.m, 0).unwrap() as usize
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
        self.incoming.clear();
        for c in &b.commands {
            self.incoming.extend(rows::row(c))
        }
        let need =
            k::ga_queue_room(&self.m, b.commands.len().try_into().unwrap()).unwrap() as usize;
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
        let nb = self.m[28] as usize;
        let sizes = room(nb, commands, ticks, frames);
        if self.q.len() < sizes[2] {
            self.q.resize(sizes[2], 0)
        }
        reserve(&mut self.incoming, sizes[2]).unwrap();
        reserve(&mut self.levels, sizes[4]).unwrap();
        reserve(&mut self.report, sizes[5]).unwrap();
        buffers(&mut self.spare, sizes, ticks, nb).unwrap();
        buffers(spare, sizes, ticks, nb).unwrap();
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
        let mut info = [0; 7];
        let end = ticks.end.0;
        let code = k::ga_reserve(&mut self.m, ticks.start.0, end, hz, &mut info).unwrap();
        returned(code, &info)?;
        let (frames, n, queued, nb) = (
            info[0] as usize,
            info[3] as usize,
            info[4] as usize,
            self.m[28] as usize,
        );
        let sizes = room(nb, queued, n, frames);
        let r = &mut self.spare;
        if buffers(r, sizes, n, nb)
            .and_then(|_| reserve(&mut self.levels, sizes[4]))
            .and_then(|_| reserve(&mut self.report, sizes[5]))
            .is_err()
        {
            return Err(error(k::ga_alloc_failure(&mut self.m, end).unwrap(), &info));
        }
        if info[6] != 0 {
            std::hint::black_box(vec![0u8; info[6] as usize]);
        }
        r.samples.resize(sizes[3], 0.);
        self.levels.resize(sizes[4], 0);
        self.report.resize(sizes[5], 0);
        let status = k::ga_render(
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
        )
        .unwrap();
        assert_eq!(status, 0);
        r.rate = self.m[0] as _;
        r.ticks = ticks;
        r.first = info[5];
        r.repeated = self.m[33] as _;
        for (i, (id, l)) in r.levels.iter_mut().enumerate() {
            *id = BusId(self.bank.buses[i * 24]);
            for tick in self.levels.chunks_exact(nb * 4) {
                let w = &tick[4 * i..];
                l.push(Level {
                    peak: rows::f(w[0]),
                    rms: rows::f(w[1]),
                    clipped: w[2] as _,
                    silent: w[3] != 0,
                });
            }
        }
        for w in self.report.chunks_exact(20).take(self.m[29] as _) {
            r.sounds.push(Span {
                key: rows::key(w),
                sound: SoundId(w[6]),
                bus: BusId(w[7]),
                onset: w[8],
                from: w[9],
                end: (w[10] != 0).then_some(w[11]),
            });
        }
        for w in self.report.chunks_exact(20).take(self.m[30] as _) {
            r.dropped.push(rows::key(&w[12..]));
        }
        for w in self.report.chunks_exact(20).take(self.m[31] as _) {
            r.late.push(Late {
                sequence: w[18],
                by: w[19],
            });
        }
        std::mem::swap(out, r);
        Ok(())
    }
}
