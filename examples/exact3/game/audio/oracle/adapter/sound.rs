pub struct Audio {
    pub(crate) buses: Vec<u64>,
    pub(crate) sounds: Vec<u64>,
    pub(crate) data: Vec<u8>,
}
use crate::{k, rows::bits};
const WIDTH: usize = 24;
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
            w[5] = s.data.len() as _;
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
fn reason(code: u32) -> Option<&'static str> {
    if code == 0 {
        return None;
    }
    Some([
        "",
        "samples have a rate above zero",
        "samples hold one frame or more",
        "stereo samples hold a left and a right for each frame",
        "samples hold fewer than 2^31 frames",
        "an oscillator's frequency is finite and above zero",
        "a sound lasts more than zero seconds and at most 300",
        "an envelope's times are from 0 to 300 seconds and its sustain from 0 to 1",
        "a filter's cutoffs are from 0 to 10^6 Hz",
        "an inverse or exponential model's values are from 0 to 10^9, its reference above 0",
        "a linear model's values are from 0 to 10^9, its max above its reference, its rolloff at most 1"
    ][code as usize])
}
fn refused(code: u32, w: [u64; 4]) -> Refused {
    let id = w[0];
    match code {
        464 => refusal::unknown_sound(id),
        472 => refusal::sounds_bytes(id),
        473 => refusal::bus_twice(id),
        474 => refusal::sound_twice(id),
        475 => refusal::sound_refused(id, reason(w[1] as _).unwrap()),
        476 => refusal::bus_same_id(id),
        477 => refusal::sound_same_id(id),
        486 => refusal::sound_heard_plain(id),
        _ => panic!("bank status {code}"),
    }
}
impl Default for Audio {
    fn default() -> Self {
        Self::new()
    }
}
impl Audio {
    pub fn new() -> Self {
        Self {
            buses: vec![],
            sounds: vec![],
            data: vec![],
        }
        .bus("master")
    }
    fn register(mut self, name: &str, op: u32, w: [u64; WIDTH], pcm: &[i32]) -> Self {
        let a = if op == 0 {
            &mut self.buses
        } else {
            &mut self.sounds
        };
        let used = a.len();
        let size = self.data.len();
        let mut err = [0; 4];
        let mut sizes = [0; 2];
        assert!(k::ga_bank_room(
            op,
            used.try_into().unwrap(),
            size.try_into().unwrap(),
            name.len().try_into().unwrap(),
            pcm.len().try_into().unwrap(),
            &mut sizes
        )
        .unwrap());
        a.resize(sizes[0] as _, 0);
        self.data.resize(sizes[1] as _, 0);
        let code = k::ga_register(
            a,
            &mut self.data,
            name.as_bytes(),
            &w,
            pcm,
            op,
            used.try_into().unwrap(),
            size.try_into().unwrap(),
            &mut err,
        )
        .unwrap();
        if code != 0 {
            raise(refused(code, err))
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
        let pcm: Vec<_> = match source {
            Source::Samples(s) => s.data.iter().copied().map(i32::from).collect(),
            _ => vec![],
        };
        self.register(name, 1, w, &pcm)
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
    fn name(&self, row: &[u64]) -> &str {
        let start = row[19] as usize;
        std::str::from_utf8(&self.data[start..][..row[20] as usize]).unwrap()
    }
    pub fn buses(&self) -> impl Iterator<Item = (BusId, &str)> {
        self.buses
            .chunks_exact(WIDTH)
            .enumerate()
            .map(|(i, w)| (BusId(w[0]), if i == 0 { "master" } else { self.name(w) }))
    }
    pub fn sounds(&self) -> impl Iterator<Item = (SoundId, &str)> {
        self.sounds
            .chunks_exact(WIDTH)
            .map(|w| (SoundId(w[0]), self.name(w)))
    }
    pub fn sound_name(&self, id: SoundId) -> Option<&str> {
        let p = k::ga_lookup(&self.sounds, id.0).unwrap();
        (p != u32::MAX).then(|| self.name(&self.sounds[p as usize..]))
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut dst = vec![
            0;
            k::ga_bank_bytes(
                self.buses.len() as _,
                self.sounds.len() as _,
                self.data.len() as _
            )
            .unwrap() as usize
        ];
        let n = k::ga_bank_encode(&self.buses, &self.sounds, &self.data, &mut dst).unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(n as _);
        dst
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
        let mut cap = k::ga_bank_capacity(0).unwrap() as usize;
        loop {
            let mut buses = vec![0; cap];
            let mut sounds = vec![0; cap];
            let mut info = [0; 4];
            match k::ga_bank_decode(bytes, &mut buses, &mut sounds, seed, plain, &mut info).unwrap()
            {
                8 => {
                    cap = k::ga_bank_capacity(cap as _).unwrap() as _;
                    assert_ne!(cap, 0)
                }
                0 => {
                    buses.truncate(info[2] as _);
                    sounds.truncate(info[3] as _);
                    return Ok(Self {
                        buses,
                        sounds,
                        data: bytes.to_vec(),
                    });
                }
                code => return Err(refused(code, info)),
            }
        }
    }
}
