// Rust data declarations are copied without method bodies by integrate.sh.
include!("values.rs");
mod k {
    include!(env!("K_BINDINGS"));
}
use exact_game_core::Tick;
pub const MAX_BUFFERED_BLOCKS: usize = 94;

impl From<Exm1Header> for k::MusicHeader {
    fn from(h: Exm1Header) -> Self {
        Self {
            channels: h.channels.into(),
            rate: h.sample_rate,
            total: h.total_frames,
            start: h.loop_start_frame,
            end: h.loop_end_frame,
            bar: h.frames_per_bar,
            blocks: h.block_count,
            error: 0,
        }
    }
}
fn result(h: k::MusicHeader, code: u32, index: u32) -> Result<(), BlockError> {
    use BlockError::*;
    Err(match code {
        0 => return Ok(()),
        1 => Truncated,
        2 => BadMagic,
        3 => InvalidChannels(u16::try_from(h.channels).unwrap()),
        4 => InvalidRate,
        5 => InvalidBarFrames,
        6 => InvalidLoop {
            start: h.start,
            end: h.end,
            total: h.total,
        },
        7 => BufferTooSmall,
        9 => panic!("attempt to add with overflow"),
        8 => BlockOutOfRange {
            index,
            count: h.blocks,
        },
        256..=511 => CorruptStepIndex(u8::try_from(code - 256).unwrap()),
        _ => panic!("K status {code}"),
    })
}
impl Exm1Header {
    pub fn block_bytes(&self) -> usize {
        k::game_music_stride(self.channels.into()).unwrap() as usize
    }
    pub fn valid_frames(&self, i: u32) -> usize {
        k::game_music_valid(self.total_frames, i).unwrap() as usize
    }
    pub fn block_slice<'a>(&self, blob: &'a [u8], i: u32) -> Result<&'a [u8], BlockError> {
        let h = (*self).into();
        let b = k::game_music_block(&h, i, blob.len() as u64).unwrap();
        result(h, b.error, i)?;
        Ok(&blob[b.offset as usize..][..self.block_bytes()])
    }
}
pub fn encode_exm1(src: &[f32], m: TrackMeta) -> Result<Vec<u8>, BlockError> {
    let h = k::game_music_plan(
        src.len() as u64,
        m.channels.into(),
        m.sample_rate,
        m.frames_per_bar,
        m.loop_start_frame,
        m.loop_end_frame,
    )
    .unwrap();
    result(h, h.error, 0)?;
    let mut dst = vec![0; k::game_music_bytes(h.blocks, h.channels).unwrap() as usize];
    assert!(k::game_music_header(&h, &mut dst[..40]).unwrap());
    let stride = k::game_music_stride(h.channels).unwrap() as usize;
    let mut state = 0xffff;
    for (block, slot) in src
        .chunks(1024 * h.channels as usize)
        .zip(dst[40..].chunks_exact_mut(stride))
    {
        state = k::game_music_encode(block, slot, h.channels, state).unwrap();
    }
    Ok(dst)
}
pub fn parse_exm1_header(src: &[u8]) -> Result<Exm1Header, BlockError> {
    let h = k::game_music_parse(&src[..src.len().min(40)]).unwrap();
    result(h, h.error, 0)?;
    Ok(Exm1Header {
        channels: u16::try_from(h.channels).unwrap(),
        sample_rate: h.rate,
        total_frames: h.total,
        loop_start_frame: h.start,
        loop_end_frame: h.end,
        frames_per_bar: h.bar,
        block_count: h.blocks,
    })
}
pub fn decode_exm1_block(
    h: &Exm1Header,
    index: u32,
    src: &[u8],
    dst: &mut [f32],
) -> Result<usize, BlockError> {
    let n = h.valid_frames(index);
    let out = dst.len().min(2048);
    let code = k::game_music_decode(
        block_loan(src),
        &mut dst[..out],
        h.channels.into(),
        u32::try_from(n).unwrap(),
    )
    .unwrap();
    if code == 2 {
        return Err(BlockError::BufferTooSmall);
    }
    result((*h).into(), code, index)?;
    Ok(n)
}
// Preserve overlength errors with one byte beyond the longest legal block.
fn block_loan(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.len().min(1032)]
}

// Even lengths keep stereo frames together. Tests lower the loan size
// without changing the track, request, or scheduler span.
fn loan() -> usize {
    if std::env::var_os("PORT_SMALL_LOANS").is_some() {
        254
    } else {
        u32::MAX as usize - 1
    }
}
pub struct StreamQueue {
    h: Exm1Header,
    q: k::MusicQueue,
    tags: Vec<u64>,
    pcm: Vec<f32>,
    fault: bool,
}
impl StreamQueue {
    pub fn new(h: Exm1Header, capacity: usize) -> Self {
        let n = k::game_music_capacity(capacity as u64).unwrap() as usize;
        Self {
            h,
            q: k::game_music_new().unwrap(),
            tags: vec![0; n],
            pcm: vec![0.; n * 2048],
            fault: false,
        }
    }
    pub fn header(&self) -> Exm1Header {
        self.h
    }
    pub fn generation(&self) -> u64 {
        self.q.generation
    }
    pub fn cursor_frame(&self) -> u64 {
        self.q.cursor
    }
    pub fn underrun_frames(&self) -> u64 {
        self.q.missed
    }
    pub fn capacity_blocks(&self) -> usize {
        self.tags.len()
    }
    pub fn buffered_blocks(&self) -> usize {
        self.q.used as usize
    }
    pub fn credits_available(&self) -> usize {
        self.tags.len() - self.buffered_blocks()
    }
    pub fn with_stale_generation_fault(mut self) -> Self {
        self.fault = true;
        self
    }
    pub fn seek(&mut self, frame: u64) {
        self.q = k::game_music_seek(&self.q, frame, self.h.total_frames).unwrap();
    }
    pub fn push_block(&mut self, g: u64, i: u32, src: &[u8]) -> Result<bool, BlockError> {
        let old = self.q.used;
        self.q = k::game_music_push(
            &self.h.into(),
            &self.q,
            &mut self.tags,
            &mut self.pcm,
            g,
            i,
            block_loan(src),
            self.fault,
        )
        .unwrap();
        result(self.h.into(), self.q.error, i)?;
        Ok(self.q.used != old)
    }
    pub fn feed_from_blob(&mut self, blob: &[u8]) -> Result<usize, BlockError> {
        let old = self.q.used;
        loop {
            let b = k::game_music_fetch(&self.h.into(), &self.q, &self.tags, blob.len() as u64)
                .unwrap();
            if b.error == 10 {
                break;
            }
            result(self.h.into(), b.error, b.index)?;
            let src = &blob[b.offset as usize..][..self.h.block_bytes()];
            self.push_block(self.generation(), b.index, src)?;
        }
        Ok((self.q.used - old) as usize)
    }
    pub fn next_block_to_fetch(&self) -> u32 {
        k::game_music_next(
            &self.q,
            &self.tags,
            self.h.loop_start_frame,
            self.h.loop_end_frame,
        )
        .unwrap()
        .try_into()
        .unwrap_or_else(|_| panic!("attempt to add with overflow"))
    }
    pub fn render_add(&mut self, n: usize, g: f32, dst: &mut [f32]) {
        let mut done = 0;
        let limit = loan();
        loop {
            let base = done * 2;
            let available = dst.len() - base;
            let frames = if available > limit {
                (n - done).min(limit / 2)
            } else {
                n - done
            };
            self.q = k::game_music_render_wide(
                &self.q,
                &self.tags,
                &self.pcm,
                &mut dst[base..][..available.min(limit)],
                frames as u64,
                g,
                self.h.loop_start_frame,
                self.h.loop_end_frame,
            )
            .unwrap();
            match self.q.error {
                0 => {}
                2 => panic!(
                    "index out of bounds: the len is {} but the index is {}",
                    dst.len(),
                    self.q
                        .failed
                        .checked_add(base as u64)
                        .expect("attempt to multiply with overflow")
                ),
                3 => panic!("attempt to add with overflow"),
                4 => panic!("attempt to multiply with overflow"),
                code => panic!("unexpected render status {code}"),
            }
            done += frames;
            if done == n {
                break;
            }
        }
    }
}
pub fn tick_frame_count(t: Tick, rate: u32, hz: u32) -> usize {
    let clock = k::game_music_checked_tick(t.0, rate, hz).unwrap();
    match clock.error {
        0 => clock.frames as usize,
        1 => panic!("attempt to divide by zero"),
        2 => panic!("attempt to add with overflow"),
        code => panic!("unexpected tick status {code}"),
    }
}
pub fn mix_pre_clamp(a: &[f32], b: &[f32], bus: f32, master: f32, dst: &mut Vec<f32>) -> u64 {
    let n = k::game_music_common(a.len() as u64, b.len() as u64).unwrap() as usize;
    dst.resize(n, 0.);
    let limit = loan();
    let mut clips = 0u64;
    for ((left, right), out) in a[..n]
        .chunks(limit)
        .zip(b[..n].chunks(limit))
        .zip(dst.chunks_mut(limit))
    {
        clips += u64::from(k::game_music_mix(left, right, out, bus, master).unwrap());
    }
    clips
}
pub struct MusicScheduler {
    s: k::MusicScheduler,
    slots: [Option<StreamQueue>; 4],
}
impl MusicScheduler {
    pub fn new(rate: u32, hz: u32) -> Self {
        Self {
            s: k::game_music_scheduler(rate, hz).unwrap(),
            slots: Default::default(),
        }
    }
    pub fn active_layers(&self) -> usize {
        self.s.count as usize
    }
    pub fn rendered_frames(&self) -> u64 {
        self.s.now
    }
    pub fn transitions_fired(&self) -> u32 {
        self.s.fired
    }
    fn supply(&mut self, make: impl FnOnce(usize) -> StreamQueue) {
        let c = self.s.pending;
        let q = make(c.track as usize);
        self.s = k::game_music_accept(&self.s, &c, &q.h.into(), &q.q).unwrap();
        assert_eq!(self.s.error, 0);
        let l = k::game_music_layer(&self.s, self.s.count - 1).unwrap();
        self.slots[l.slot as usize] = Some(q);
    }
    pub fn schedule(&mut self, cmd: MusicCommand, make: impl FnOnce(usize) -> StreamQueue) {
        let c = match cmd {
            MusicCommand::Play {
                track,
                transition,
                fade_ticks,
                gain,
            } => k::MusicCommand {
                track: track as u64,
                transition: transition as u32,
                fade: fade_ticks,
                gain,
                ..Default::default()
            },
            MusicCommand::Stop { fade_ticks } => k::MusicCommand {
                stop: true,
                fade: fade_ticks,
                ..Default::default()
            },
        };
        self.s = k::game_music_request(&self.s, &c).unwrap();
        assert_eq!(self.s.error, 0, "invalid transition or fade");
        if k::game_music_need(&self.s).unwrap() {
            self.supply(make);
        }
    }
    pub fn feed_all(&mut self, f: impl FnMut(usize) -> &'static [u8]) {
        self.feed_with(f)
    }
    pub fn feed_with<'a>(&mut self, mut f: impl FnMut(usize) -> &'a [u8]) {
        for i in 0..self.s.count {
            let mut l = k::game_music_layer(&self.s, i).unwrap();
            let q = self.slots[l.slot as usize].as_mut().unwrap();
            q.q = l.queue;
            let _ = q.feed_from_blob(f(l.cmd.track as usize));
            l.queue = q.q;
            self.s = k::game_music_store(&self.s, i, &l).unwrap();
        }
    }
    pub fn render_tick(
        &mut self,
        t: Tick,
        out: &mut Vec<f32>,
        mut make: impl FnMut(usize) -> StreamQueue,
    ) -> usize {
        let n = tick_frame_count(t, self.s.rate, self.s.hz);
        let mut at = out.len();
        out.resize(at + 2 * n, 0.);
        while at < out.len() {
            let frames =
                k::game_music_until(&self.s, u32::try_from((out.len() - at) / 2).unwrap()).unwrap();
            if frames == 0 {
                self.supply(&mut make);
                continue;
            }
            for i in 0..self.s.count {
                let l = k::game_music_layer(&self.s, i).unwrap();
                let q = self.slots[l.slot as usize].as_ref().unwrap();
                let mut next = l;
                let mut parts = out[at..][..2 * frames as usize]
                    .chunks_mut(loan())
                    .peekable();
                while let Some(part) = parts.next() {
                    let commit = if parts.peek().is_none() { frames } else { 0 };
                    next = k::game_music_part(
                        &next,
                        &q.tags,
                        &q.pcm,
                        part,
                        (part.len() / 2) as u32,
                        commit,
                    )
                    .unwrap();
                    assert_eq!(next.queue.error, 0, "queue or fade refusal");
                }
                self.s = k::game_music_store(&self.s, i, &next).unwrap();
            }
            self.s = k::game_music_finish(&self.s, frames).unwrap();
            assert_eq!(self.s.error, 0, "rendered frame count overflow");
            for j in 0..4 {
                if !(0..self.s.count).any(|i| k::game_music_layer(&self.s, i).unwrap().slot == j) {
                    self.slots[j as usize] = None;
                }
            }
            at += 2 * frames as usize;
        }
        n
    }
}
