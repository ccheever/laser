pub struct Audio {
    pub(crate) buses: Vec<u64>,
    pub(crate) sounds: Vec<u64>,
    pub(crate) data: Vec<u8>,
}
use crate::{k, rows::bits};
const WIDTH: usize = 24;
// K takes the bank in windows and parts, so no bank length is held in
// 32 bits. The sizes are costs: any of them gives the same answer. Reading
// uses K's smallest window so every comparison with Rust crosses window ends.
const WINDOW: u32 = 64;
const STEP: u32 = 2;
const WRITE_WINDOW: u32 = 1 << 20;
const PART: usize = 1 << 20;
const ST: usize = 32;
fn blank() -> [u64; WIDTH] {
    defaults(0, 1, 0., 0.)
}
fn defaults(rate: u32, channels: u32, low: f32, high: f32) -> [u64; WIDTH] {
    let mut w = [0; WIDTH];
    k::ga_source_defaults(&mut w, rate, channels, low, high).unwrap();
    w
}
fn source_row(source: &Source) -> [u64; WIDTH] {
    let mut w = blank();
    let (seconds, e) = match source {
        Source::Samples(s) => {
            w[2] = s.stereo as _;
            w[3] = s.rate as _;
            w[5] = s.data.len().try_into().unwrap();
            return w;
        }
        Source::Oscillator(o) => {
            w[1] = o.wave as u64 + 1;
            w[6] = bits(o.hz);
            (o.seconds, o.envelope)
        }
        Source::Noise(n) => {
            w[1] = 5;
            (n.seconds, n.envelope)
        }
    };
    w[7..12].copy_from_slice(&[
        bits(seconds),
        bits(e.attack),
        bits(e.decay),
        bits(e.sustain),
        bits(e.release),
    ]);
    w
}
pub(crate) fn reason(code: u32) -> Option<&'static str> {
    if code == 0 {
        return None;
    }
    Some(static_reason(code))
}
fn refused(code: u32, w: [u64; 4]) -> Refused {
    refusal::made(code, &w, "")
}
impl Default for Audio {
    fn default() -> Self {
        Self::new()
    }
}
impl Audio {
    pub fn new() -> Self {
        let mut buses = vec![0; WIDTH];
        assert_eq!(k::ga_bank_new(&mut buses).unwrap(), 0);
        Self {
            buses,
            sounds: vec![],
            data: vec![],
        }
    }
    fn register(mut self, name: &str, op: u32, w: [u64; WIDTH], pcm: &[i16]) -> Self {
        let a = if op == 0 {
            &mut self.buses
        } else {
            &mut self.sounds
        };
        let used = a.len();
        let size = self.data.len();
        let mut err = [0; 4];
        let mut sizes = [0; 3];
        assert!(k::ga_bank_room(
            op,
            used.try_into().unwrap(),
            size as u64,
            name.len() as u64,
            pcm.len() as u64,
            &mut sizes
        )
        .unwrap());
        a.resize(sizes[0].try_into().unwrap(), 0);
        self.data.resize(sizes[1].try_into().unwrap(), 0);
        let code = k::ga_register(
            a,
            k::name_hash(name.as_bytes()),
            name.len() as u64,
            &w,
            pcm.len() as u64,
            op,
            used.try_into().unwrap(),
            size as u64,
            sizes[2] - size as u64,
            &mut err,
        )
        .unwrap();
        if code != 0 {
            raise(refused(code, err))
        }
        if op >= 2 {
            return self;
        }
        self.data.resize(sizes[2].try_into().unwrap(), 0);
        let mut at = size;
        for part in k::name_parts(name.as_bytes()) {
            assert!(k::ga_bank_text(&mut self.data[at..][..part.len()], 0, part).unwrap());
            at += part.len();
        }
        // K writes the samples in parts, each lent where the row says.
        let base = a[used + 4] as usize;
        for (i, part) in pcm.chunks(PART).enumerate() {
            let pcm: Vec<i32> = part.iter().copied().map(i32::from).collect();
            let at = base + 2 * PART * i;
            assert!(k::ga_bank_samples(&mut self.data[at..][..2 * part.len()], 0, &pcm).unwrap());
        }
        self
    }
    pub fn bus(self, name: &str) -> Self {
        let mut w = blank();
        w[1] = 8;
        self.register(name, 0, w, &[])
    }
    pub fn sound(self, name: &str, source: Source) -> Self {
        let w = source_row(&source);
        match source {
            Source::Samples(s) => self.register(name, 1, w, &s.data),
            _ => self.register(name, 1, w, &[]),
        }
    }
    pub fn filter(self, name: &str, filter: Filter) -> Self {
        let mut w = blank();
        w[12] = bits(filter.low_pass);
        w[13] = bits(filter.high_pass);
        self.register(name, 2, w, &[])
    }
    pub fn distance(self, name: &str, d: Distance) -> Self {
        let (tag, [a, b, c]) = d.words();
        let mut w = blank();
        w[14..18].copy_from_slice(&[tag as _, bits(a), bits(b), bits(c)]);
        self.register(name, 3, w, &[])
    }
    fn entry(&self, row: &[u64]) -> (u64, &str) {
        let mut span = [0; 3];
        assert!(k::ga_bank_span(row, self.data.len() as u64, &mut span).unwrap());
        let name = match span[1] {
            u64::MAX => "master",
            start => std::str::from_utf8(&self.data[start as usize..][..span[2] as usize]).unwrap(),
        };
        (span[0], name)
    }
    pub fn buses(&self) -> impl Iterator<Item = (BusId, &str)> {
        self.buses.chunks_exact(WIDTH).map(|w| {
            let (id, name) = self.entry(w);
            (BusId(id), name)
        })
    }
    pub fn sounds(&self) -> impl Iterator<Item = (SoundId, &str)> {
        self.sounds.chunks_exact(WIDTH).map(|w| {
            let (id, name) = self.entry(w);
            (SoundId(id), name)
        })
    }
    pub fn sound_name(&self, id: SoundId) -> Option<&str> {
        let p = k::ga_lookup(&self.sounds, id.0).unwrap();
        (p != u32::MAX).then(|| self.entry(&self.sounds[p as usize..]).1)
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut st = [0; ST];
        assert!(k::ga_bank_write_begin(&mut st, WRITE_WINDOW).unwrap());
        let (mut out, mut dst) = (Vec::new(), Vec::new());
        while st[0] < 6 {
            dst.resize(st[3] as usize, 0);
            let at = st[1] as usize;
            let piece = &self.data[at..][..st[2] as usize];
            let n = k::ga_bank_write(&mut dst, 0, &mut st, &self.buses, &self.sounds, piece, at as u64).unwrap();
            assert_ne!(n, u32::MAX);
            out.extend_from_slice(&dst[..n as usize]);
        }
        if st[0] == 7 {
            panic!("a length fits in 32 bits: TryFromIntError(())");
        }
        out
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Refused> {
        Self::read(bytes, false, 0)
    }
    pub fn decode_plain(bytes: &[u8]) -> Result<Self, Refused> {
        Self::read(bytes, true, 0)
    }
    #[cfg(debug_assertions)]
    pub fn decode_seeded(bytes: &[u8], seed: Fault) -> Result<Self, Refused> {
        Self::read(bytes, false, seed as u32 + 1)
    }
    fn read(bytes: &[u8], plain: bool, seed: u32) -> Result<Self, Refused> {
        let mut st = [0; ST];
        assert!(k::ga_bank_begin(&mut st, bytes.len() as u64, seed, plain, WINDOW, STEP).unwrap());
        let (mut buses, mut sounds) = (Vec::new(), Vec::new());
        while st[0] < 4 {
            grow(&mut buses, st[3]);
            grow(&mut sounds, st[4]);
            let at = st[1] as usize;
            let src = &bytes[at..][..st[2] as usize];
            match k::ga_bank_step(src, &mut st, &mut buses, &mut sounds).unwrap() {
                0 | 8 => {}
                u32::MAX => panic!("bank stream rejected {st:?}"),
                code => return Err(refused(code, [st[6], st[7], 0, 0])),
            }
        }
        buses.truncate(st[8].try_into().unwrap());
        sounds.truncate(st[9].try_into().unwrap());
        Ok(Self {
            buses,
            sounds,
            data: bytes.to_vec(),
        })
    }
}
fn grow(rows: &mut Vec<u64>, words: u64) {
    let words = usize::try_from(words).unwrap();
    if rows.len() < words {
        // Doubling stops at the binding's slice limit, so a bank is never
        // refused below it (WORKAROUNDS, reviews item 3).
        let cap = (u32::MAX as usize).max(words);
        rows.resize(words.max(2 * rows.len()).min(cap), 0);
    }
}

fn static_reason(code: u32) -> &'static str {
    let mut bytes = [0; 128];
    let n = k::ga_sound_reason(code, &mut bytes).unwrap();
    let text = STATIC_REASONS[code as usize];
    assert_eq!(text.as_bytes(), &bytes[..n as usize]);
    text
}
