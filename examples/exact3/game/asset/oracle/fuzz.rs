// Differential fuzzer (WORKAROUNDS R11, R12). One process links the stock
// crate (`stock`) and the overlay crate whose bodies call K (`kport`). Each
// generated input runs through the same client code against both, and the
// observed results (values, refusals, panics and their text) must be equal.
// Floats are printed with `{:?}`, which keeps every bit of a finite value and
// signed zero, and prints every NaN as `NaN` (R4: NaN compared by class).
//
// Usage: fuzz VECTORS CASES_PER_ENTRY SEED
// VECTORS is the Rust-generated packet file; every record, catalogue and
// bundle in it seeds the generator. The run fails at the first difference and
// prints its entry point, case number, input and both answers.
use std::fmt::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
    fn chance(&mut self, num: u64, den: u64) -> bool {
        self.next() % den < num
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.below(xs.len())]
    }
}

const WORDS: [u32; 34] = [
    0, 1, 2, 3, 4, 5, 7, 8, 15, 16, 31, 32, 255, 256, 257, 1023, 1024, 4096, 16383, 16384, 16385,
    65535, 65536, 65537, 0x0400_0000, 0x0800_0000, 0x3fff_ffff, 0x4000_0000, 0x4000_0001,
    0x7fff_ffff, 0x8000_0000, 0x8000_0001, 0xffff_fffe, 0xffff_ffff,
];
const FLOATS: [f32; 16] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    2.0,
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    1.000_000_1,
    0.999_999_94,
    f32::MIN_POSITIVE,
    1.0e-40,
    -1.0e-40,
    f32::MAX,
    0.707_106_77,
];

fn put32(b: &mut [u8], at: usize, v: u32) {
    if at + 4 <= b.len() {
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
}
fn get32(b: &[u8], at: usize) -> u32 {
    if at + 4 <= b.len() {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
    } else {
        0
    }
}

// Offsets in the first 128 bytes carry headers and first rows; prefer them.
fn offset(r: &mut Rng, len: usize, align: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let span = if r.chance(2, 3) { len.min(128) } else { len };
    let at = r.below(span);
    if r.chance(3, 4) {
        at - at % align
    } else {
        at
    }
}

fn mutate(r: &mut Rng, b: &mut Vec<u8>, pool: &[Vec<u8>]) {
    let edits = if r.chance(1, 8) { 0 } else { 1 + r.below(3) };
    for _ in 0..edits {
        let len = b.len();
        match r.below(12) {
            0 if len > 0 => {
                let at = r.below(len);
                b[at] ^= 1 << r.below(8);
            }
            1 if len > 0 => {
                let at = offset(r, len, 1);
                b[at] = r.pick(&[0u8, 1, 2, 3, 4, 5, 6, 7, 0x7f, 0x80, 0xfe, 0xff]);
            }
            2 | 3 if len >= 4 => {
                let at = offset(r, len - 3, 4);
                let old = get32(b, at);
                let v = match r.below(6) {
                    0 => old.wrapping_add(1),
                    1 => old.wrapping_sub(1),
                    2 => old.wrapping_mul(2),
                    3 => old / 2,
                    _ => r.pick(&WORDS),
                };
                put32(b, at, v);
            }
            4 if len > 0 => {
                let cut = if r.chance(1, 2) { len - 1 - r.below(len.min(40)) } else { r.below(len) };
                b.truncate(cut);
            }
            5 => {
                let n = 1 + r.below(64);
                let zero = r.chance(1, 2);
                for _ in 0..n {
                    let v = if zero { 0 } else { r.next() as u8 };
                    b.push(v);
                }
            }
            6 if len > 0 => {
                let w = r.pick(&[4usize, 8, 24, 32, 56, 64]).min(len);
                let from = r.below(len - w + 1);
                let window: Vec<u8> = b[from..from + w].to_vec();
                let at = r.below(len + 1);
                b.splice(at..at, window);
            }
            7 if len > 0 => {
                let w = r.pick(&[4usize, 8, 24, 32, 56, 64]).min(len);
                let from = r.below(len - w + 1);
                b.drain(from..from + w);
            }
            8 if len >= 8 => {
                let w = r.pick(&[4usize, 24, 32, 64]).min(len / 2);
                let a = r.below(len - w + 1);
                let c = r.below(len - w + 1);
                if a + w <= c || c + w <= a {
                    for i in 0..w {
                        b.swap(a + i, c + i);
                    }
                }
            }
            9 if !pool.is_empty() => {
                let other = &pool[r.below(pool.len())];
                let at = r.below(len + 1);
                let from = r.below(other.len() + 1);
                b.truncate(at);
                b.extend_from_slice(&other[from..]);
            }
            10 if len >= 4 => {
                let at = offset(r, len - 3, 4);
                put32(b, at, r.pick(&FLOATS).to_bits());
            }
            11 if len > 0 => {
                let at = r.below(len);
                let n = (1 + r.below(16)).min(len - at);
                b[at..at + n].fill(0);
            }
            _ => {}
        }
    }
}

macro_rules! client {
    ($m:ident, $a:ident, $c:ident, $g:ident) => {
        #[allow(clippy::all)]
        mod $m {
            use super::*;
            use $a::{
                animation::{AnimatedModel, OwnedAnimatedModel},
                Arrival, Shelf, Target,
                bundle::AssetBundle,
                catalogue::{self, Catalogue, Cells, Entry, Place},
                model::ModelRecord,
                model_picture::{Encoding, EncodingSet, Mips},
                record::{self, Cut, ReadSeed, Rect, Sampling},
                Kind,
            };
            use $c::data::{Data, Reader};

            pub const SEEDS: [ReadSeed; 25] = [
                ReadSeed::WrappingSize,
                ReadSeed::DecodedSizeUnchecked,
                ReadSeed::RectsUnchecked,
                ReadSeed::LengthUnchecked,
                ReadSeed::ChannelsUnchecked,
                ReadSeed::VersionUnchecked,
                ReadSeed::OrderUnchecked,
                ReadSeed::PlaceUnchecked,
                ReadSeed::PaletteUnchecked,
                ReadSeed::IndexUnchecked,
                ReadSeed::LinearScan,
                ReadSeed::DigestUnchecked,
                ReadSeed::WrittenWhole,
                ReadSeed::CheckedEachStep,
                ReadSeed::FrameUnchecked,
                ReadSeed::OwnSkipped,
                ReadSeed::SecondRegistration,
                ReadSeed::FirstOwnerOnly,
                ReadSeed::OwnAsArray,
                ReadSeed::PivotEveryPicture,
                ReadSeed::GlyphIndexEachVertex,
                ReadSeed::PlaceholderSampled,
                ReadSeed::KeepersUnchecked,
                ReadSeed::WarnUnarrived,
                ReadSeed::CapabilitiesUnchecked,
            ];

            fn h(b: &[u8]) -> u64 {
                // FNV-1a, enough to compare large outputs.
                b.iter().fold(0xcbf2_9ce4_8422_2325u64, |x, &c| (x ^ c as u64).wrapping_mul(0x100_0000_01b3))
            }

            pub fn picture(b: &[u8], seed: usize, o: &mut String) {
                let r = if seed == 0 { record::picture(b) } else { record::picture_seeded(b, SEEDS[seed - 1]) };
                let p = match r {
                    Err(e) => return write!(o, "E{e:?}").unwrap(),
                    Ok(p) => p,
                };
                let frames = p.frames();
                write!(o, "{} {} {:?} {} {frames}", p.width, p.height, p.sampling, p.border).unwrap();
                let mut first = 0;
                for i in [0, 1, 2, frames.wrapping_sub(1), frames, frames.wrapping_add(1), u32::MAX] {
                    let rect = p.rect(i);
                    if i == 0 {
                        first = rect.map_or(0, |r| r.name);
                    }
                    write!(o, "|{rect:?}").unwrap();
                }
                write!(o, "|{:?}|{:?}", p.named(first), p.named(first ^ 1)).unwrap();
                write!(o, "|{:?}", p.row_into(0, None, &mut [])).unwrap();
                let n = p.pixel_bytes();
                write!(o, "|{n}").unwrap();
                if n <= 1 << 20 {
                    let mut px = vec![0u8; n];
                    write!(o, "|{:?} {:x}", p.pixels_into(&mut px), h(&px)).unwrap();
                    let mut more = vec![0u8; n + 4];
                    write!(o, "|{:?}", p.pixels_into(&mut more)).unwrap();
                    if n > 0 {
                        write!(o, "|{:?}", p.pixels_into(&mut more[..n - 1])).unwrap();
                    }
                }
                let pitch = p.width as usize * 4;
                if pitch <= 1 << 16 {
                    let mut above = vec![0u8; pitch];
                    let mut row = vec![0u8; pitch];
                    let last = p.height.saturating_sub(1);
                    for y in [0, 1, 2, last, p.height, p.height.wrapping_add(1)] {
                        let a = if y == 0 { None } else { Some(&above[..]) };
                        write!(o, "|{y}:{:?} {:x}", p.row_into(y, a, &mut row), h(&row)).unwrap();
                        if y < 3 {
                            above.copy_from_slice(&row);
                        }
                    }
                    write!(o, "|{:?}", p.row_into(1, None, &mut row)).unwrap();
                    write!(o, "|{:?}", p.row_into(0, Some(&above), &mut row)).unwrap();
                    if pitch > 0 {
                        write!(o, "|{:?}", p.row_into(1, Some(&above[1..]), &mut row)).unwrap();
                        write!(o, "|{:?}", p.row_into(0, None, &mut row[1..])).unwrap();
                    }
                }
            }

            pub fn sound(b: &[u8], seed: usize, o: &mut String) {
                let r = if seed == 0 { record::sound(b) } else { record::sound_seeded(b, SEEDS[seed - 1]) };
                let s = match r {
                    Err(e) => return write!(o, "E{e:?}").unwrap(),
                    Ok(s) => s,
                };
                let n = s.len();
                write!(o, "{n} {} {}", s.is_empty(), s.frames()).unwrap();
                if n <= 1 << 20 {
                    let mut out = vec![0i16; n + 1];
                    let r = s.samples_into(&mut out[..n]);
                    let bytes: Vec<u8> = out[..n].iter().flat_map(|v| v.to_le_bytes()).collect();
                    write!(o, "|{r:?} {:x}", h(&bytes)).unwrap();
                    write!(o, "|{:?}", s.samples_into(&mut out)).unwrap();
                    if n > 0 {
                        write!(o, "|{:?}", s.samples_into(&mut out[..n - 1])).unwrap();
                    }
                }
            }

            fn lookups(c: &Catalogue<'_>, e: &Entry, o: &mut String) {
                for i in [0, 1, 2, 3, u32::MAX] {
                    write!(o, "|r{:?}|f{:?}", c.rect(e, i), c.frame(e, i)).unwrap();
                }
                // Rust's named scans every frame of a grid; past 2^16 frames
                // (caller-built entries only) that costs seconds a call.
                let frames = match e.cells {
                    Cells::Grid([a, b]) => u64::from(a) * u64::from(b),
                    Cells::Rects { count, .. } => u64::from(count),
                    Cells::Sound { .. } => 0,
                };
                if frames <= 1 << 16 {
                    let name = c.rect(e, 0).map_or(0, |r| r.name);
                    write!(o, "|n{:?}|n{:?}", c.named(e, name), c.named(e, name.wrapping_add(1))).unwrap();
                }
            }

            pub fn catalogue(b: &[u8], seed: usize, rng: &mut Rng, o: &mut String) {
                let r = if seed == 0 { Catalogue::read(b) } else { Catalogue::read_seeded(b, SEEDS[seed - 1]) };
                let c = match r {
                    Err(e) => return write!(o, "E{e:?}").unwrap(),
                    Ok(c) => c,
                };
                let n = c.len();
                write!(o, "{n} {} {} {:?}", c.is_empty(), c.layer, c.pools).unwrap();
                for i in 0..n.min(48) {
                    let e = c.entry(i);
                    write!(o, "\n{e:?}").unwrap();
                    if let Some(e) = e {
                        let mut cost = 0;
                        write!(o, "|{:?}|{:?} {cost}", c.find(e.handle), c.find_counted(e.handle, &mut cost)).unwrap();
                        write!(o, "|{:?}", c.find(e.handle.wrapping_add(1))).unwrap();
                        if i < 4 || i + 2 >= n {
                            lookups(&c, &e, o);
                        }
                    }
                }
                write!(o, "|{:?}|{:?}", c.entry(n), c.entry(usize::MAX)).unwrap();
                // A caller may build any entry (its fields are public).
                if let Some(mut e) = c.entry(rng.below(n.max(1))) {
                    for _ in 0..1 + rng.below(3) {
                        match rng.below(8) {
                            0 => e.kind = rng.pick(&[Kind::Picture, Kind::Sound, Kind::Model, Kind::ModelPicture]),
                            1 => e.cells = Cells::Grid([rng.pick(&WORDS), rng.pick(&WORDS)]),
                            2 => e.cells = Cells::Rects { first: rng.pick(&WORDS), count: rng.pick(&WORDS) },
                            3 => e.cells = Cells::Sound { rate: rng.pick(&WORDS) },
                            4 => e.size = [rng.pick(&WORDS), rng.pick(&WORDS)],
                            5 => e.border = rng.pick(&WORDS),
                            6 => e.origin = [rng.pick(&WORDS), rng.pick(&WORDS)],
                            _ => e.place = rng.pick(&[Place::Nearest, Place::Linear, Place::Own, Place::Unplaced]),
                        }
                    }
                    write!(o, "\nbuilt {e:?}").unwrap();
                    lookups(&c, &e, o);
                }
            }

            pub fn variants(b: &[u8], o: &mut String) {
                write!(o, "{:?}", catalogue::digests(b)).unwrap();
                for bits in [0u8, 1, 2, 4, 8, 3, 9, 12, 15] {
                    let mut set = EncodingSet::default();
                    for e in Encoding::PRIORITY {
                        if bits & e.bit() != 0 {
                            set = set.with(e);
                        }
                    }
                    match Catalogue::select_encoding(b, set) {
                        Ok(v) => write!(o, "|{} {:x}", v.len(), h(&v)).unwrap(),
                        Err(e) => write!(o, "|E{e:?}").unwrap(),
                    }
                }
            }

            pub fn mips(b: &[u8], o: &mut String) {
                let m = match Mips::read(b) {
                    Err(e) => return write!(o, "E{e:?}").unwrap(),
                    Ok(m) => m,
                };
                let n = m.levels();
                write!(o, "{} {} {:?} {n}", m.size, m.srgb, m.encoding).unwrap();
                for i in (0..=n.min(16)).chain([u32::MAX]) {
                    match m.level(i) {
                        Some((side, px)) => write!(o, "|{side} {} {:x}", px.len(), h(px)).unwrap(),
                        None => write!(o, "|-").unwrap(),
                    }
                }
            }

            fn geometry(m: &ModelRecord<'_>, o: &mut String) {
                let c = m.counts();
                write!(o, "{c:?} {} {:x} {} {:x}", m.vertices().len(), h(m.vertices()), m.indices().len(), h(m.indices())).unwrap();
                let span = |n: u32| (0..n.min(8)).chain([n, n.wrapping_add(1), u32::MAX]);
                for i in span(c[2]) {
                    write!(o, "|p{:?}", m.part(i)).unwrap();
                }
                for i in span(c[3]) {
                    write!(o, "|m{:?}", m.material(i)).unwrap();
                }
                for i in span(c[4]) {
                    write!(o, "|n{:?}", m.node(i)).unwrap();
                }
                for i in span(c[5]) {
                    write!(o, "|t{:?}", m.picture(i)).unwrap();
                }
            }

            pub fn model(b: &[u8], o: &mut String) {
                match ModelRecord::read(b) {
                    Err(e) => write!(o, "E{e:?}").unwrap(),
                    Ok(m) => geometry(&m, o),
                }
            }

            pub fn animated(b: &[u8], o: &mut String) {
                let a = match AnimatedModel::read(b) {
                    Err(e) => return write!(o, "E{e:?}").unwrap(),
                    Ok(a) => a,
                };
                geometry(&a.geometry, o);
                let (nodes, joints, clips) = (a.node_count(), a.joint_count(), a.clip_count());
                write!(o, "\n{nodes} {joints} {clips}").unwrap();
                let span = |n: u32| (0..n.min(8)).chain([n, u32::MAX]);
                for i in span(nodes) {
                    write!(o, "|{:?} {:?} {:?}", a.node(i), a.rest_pose(i), a.parent(i)).unwrap();
                }
                for i in span(joints) {
                    write!(o, "|{:?}", a.joint(i)).unwrap();
                }
                let verts = a.geometry.counts()[0];
                for i in span(verts) {
                    write!(o, "|{:?} {:?}", a.binding(i), a.weights(i)).unwrap();
                }
                for i in span(clips) {
                    let Some(clip) = a.clip(i) else {
                        write!(o, "|c-").unwrap();
                        continue;
                    };
                    let cn = clip.node_count();
                    write!(o, "\nclip {cn}").unwrap();
                    for n in span(cn) {
                        for t in [0, 1, 2, 3, u32::MAX] {
                            match clip.curve(n, t) {
                                None => write!(o, "|-").unwrap(),
                                Some(cv) => {
                                    let l = cv.len();
                                    write!(o, "|{l} {}", cv.is_empty()).unwrap();
                                    for k in (0..l.min(6)).chain([l, usize::MAX]) {
                                        write!(o, " {:?}", cv.key(k)).unwrap();
                                    }
                                }
                            }
                        }
                    }
                }
            }

            pub fn owned(b: &[u8], o: &mut String) {
                match OwnedAnimatedModel::read(b.to_vec()) {
                    Err(e) => write!(o, "E{e:?}").unwrap(),
                    Ok(m) => {
                        let v = m.view();
                        write!(o, "{} {:x} {} {}", m.bytes().len(), h(m.bytes()), v.node_count(), v.clip_count()).unwrap();
                        let g = v.geometry;
                        let start = g.vertices().as_ptr() as usize - m.bytes().as_ptr() as usize;
                        write!(o, " {start} {:?}", g.counts()).unwrap();
                    }
                }
            }

            pub fn bundle(b: &[u8], o: &mut String) {
                let d = match AssetBundle::decode(b) {
                    Err(e) => return write!(o, "E{e:?}").unwrap(),
                    Ok(d) => d,
                };
                for f in &d.families {
                    write!(o, "|{:?} {} {:x}", f.encoding, f.catalogue.len(), h(&f.catalogue)).unwrap();
                }
                for (digest, rec) in &d.records {
                    write!(o, "|{digest:x} {} {:x}", rec.len(), h(rec)).unwrap();
                }
                for caps in [0u32, 32, 64, 96, 128, 0xffff_ffff] {
                    write!(o, "\nsel {:?}", d.select($g::Capabilities(caps)).map(|f| f.encoding)).unwrap();
                }
                for f in &d.families {
                    match d.records_for(f) {
                        Ok(v) => write!(o, "|{}", v.iter().map(|(x, r)| format!("{x:x}:{}", r.len())).collect::<Vec<_>>().join(",")).unwrap(),
                        Err(e) => write!(o, "|E{e:?}").unwrap(),
                    }
                }
                for e in [Encoding::Rgba8, Encoding::Astc4x4, Encoding::Astc8x8, Encoding::Bc7] {
                    write!(o, "|{:?}", d.family_metrics(e)).unwrap();
                }
                match d.encode() {
                    Ok(v) => write!(o, "|enc {} {}", v.len(), v == b).unwrap(),
                    Err(e) => write!(o, "|encE{e:?}").unwrap(),
                }
            }

            pub fn facts(b: &[u8], o: &mut String) {
                let mut r = Reader::new(b);
                let got = <$a::Facts as Data>::decode(&mut r);
                write!(o, "{:?} {}", got, r.position()).unwrap();
                let mut s = Reader::new(b);
                write!(o, "|{:?} {}", <$a::Facts as Data>::skip(&mut s), s.position()).unwrap();
                if let Ok(f) = got {
                    let handles: Vec<u64> = f.rows().iter().map(|x| x.handle).collect();
                    for &x in handles.iter().take(6).chain([0u64, u64::MAX].iter()) {
                        o.push('|');
                        o.push_str(&run(|o| write!(o, "{}", f.frames($a::Picture(x))).unwrap()));
                        o.push(' ');
                        o.push_str(&run(|o| write!(o, "{:?}", f.size($a::Picture(x))).unwrap()));
                        o.push(' ');
                        o.push_str(&run(|o| write!(o, "{}", f.ticks($a::Sound(x))).unwrap()));
                    }
                    let reg = $a::register($c::Registration::new());
                    write!(o, "|{:?}", $a::resolve(f, &reg).map(|f| f.rows().len())).unwrap();
                }
            }

            fn sampling(x: u64) -> Sampling {
                if x & 1 == 0 { Sampling::Nearest } else { Sampling::Linear }
            }

            // Writers on generated arguments, including misuse that panics.
            pub fn writers(rng: &mut Rng, o: &mut String) {
                let w = rng.pick(&[0u32, 1, 2, 3, 4, 4, 6, 6, 8, 12, 16, 17, 258]);
                let hgt = rng.pick(&[0u32, 1, 2, 3, 4, 4, 6, 6, 12]);
                let n = (w * hgt * 4) as usize;
                let len = match rng.below(8) {
                    0 => n + 1 + rng.below(8),
                    1 => n.saturating_sub(1 + rng.below(4)),
                    2 => n + 4 * w as usize + rng.below(4),
                    _ => n,
                };
                let colours = rng.pick(&[1u64, 2, 255, 256, 257, 300, 1 << 32]);
                let mut px: Vec<u8> = Vec::with_capacity(len);
                for _ in 0..len / 4 {
                    px.extend(((rng.next() % colours) as u32).to_le_bytes());
                }
                for _ in 0..len % 4 {
                    px.push(rng.next() as u8);
                }
                write!(o, "{:?}", record::palette(&px).map(|p| (p.len(), h(&p.concat())))).unwrap();
                let x = if rng.chance(3, 4) { w.saturating_sub(1) } else { rng.pick(&WORDS) };
                let rects = [
                    Rect { name: rng.next(), x: 0, y: 0, w: w.min(2), h: hgt.min(2), pivot: [0, 0] },
                    Rect { name: rng.next(), x, y: 0, w: 1, h: 1, pivot: [1, 1] },
                ];
                let divides = |n: u32, d: u32| d > 0 && n % d == 0;
                let cols = rng.pick(&[1u32, 2, 3, 4]);
                let rows = rng.pick(&[1u32, 2, 3, 4]);
                let (cols, rows) = if rng.chance(3, 4) {
                    (if divides(w, cols) { cols } else { 1 }, if divides(hgt, rows) { rows } else { 1 })
                } else {
                    (cols, rows)
                };
                let cut = match rng.below(4) {
                    0 | 1 => Cut::Grid { cols, rows },
                    1 => Cut::Rects(&rects[..1]),
                    _ => Cut::Rects(&rects),
                };
                let border = rng.pick(&[0u8, 0, 0, 0, 0, 0, 1, 2]);
                let s = sampling(rng.next());
                let out = record::write_picture([w, hgt], s, border, cut, &px);
                write!(o, "|{} {:x}", out.len(), h(&out)).unwrap();
                let samples: Vec<i16> = (0..rng.below(9)).map(|_| rng.pick(&[0i16, 1, -1, 7, i16::MAX, i16::MIN, 300])).collect();
                let ch = rng.pick(&[0u8, 1, 1, 2, 2, 2, 3]);
                let rate = rng.pick(&[0u32, 1, 44100, 44100]);
                let a = record::write_sound(rate, ch, &samples);
                let b = record::write_packed_sound(rate, ch, &samples);
                write!(o, "|{:x} {:x}", h(&a), h(&b)).unwrap();
            }

            pub fn names(s: &str, o: &mut String) {
                let r = $a::Rectangle::named(s);
                write!(o, "{:?} {:?} {:?} {:?} {:?} {}", $a::Picture::named(s), $a::Sound::named(s), $a::Model::named(s), $a::Texture::named(s), r, r.frame()).unwrap();
                write!(o, " {} {}", $a::key(r.key as u64), $a::animation::clip_id(s)).unwrap();
            }

            // An arrival on a generated catalogue and records, fed in a
            // generated order with omissions, repeats, strangers and damage.
            pub fn arrival(cat: &[u8], records: &[(u64, Vec<u8>)], rng: &mut Rng, o: &mut String) {
                let shelf = Shelf::default();
                if rng.chance(1, 3) {
                    shelf.seed(SEEDS[rng.below(SEEDS.len())]);
                }
                let bound = rng.pick(&[0u32, 1, 64, 4096, 1 << 20, 1 << 20, u32::MAX, u32::MAX]);
                let mut a = match Arrival::begin(&shelf, cat.to_vec(), bound) {
                    Err(e) => return write!(o, "E{e:?} {}", shelf.ready()).unwrap(),
                    Ok(a) => a,
                };
                if rng.chance(1, 4) {
                    a.seed(SEEDS[rng.below(SEEDS.len())]);
                }
                let wanted: Vec<u64> = a.wanted().collect();
                write!(o, "{:x?} {:?} {}", wanted, a.missing(), a.is_complete()).unwrap();
                for e in shelf.entries().iter().take(4) {
                    if e.place == Place::Own {
                        write!(o, "|k{}", shelf.keep(e.handle, e.size)).unwrap();
                    }
                }
                let mut log = String::new();
                for step in 0..64 {
                    match rng.below(6) {
                        0 | 1 if !records.is_empty() => {
                            let (d, mut bytes) = records[rng.below(records.len())].clone();
                            if rng.chance(1, 8) {
                                mutate(rng, &mut bytes, &[]);
                            }
                            let d = if rng.chance(1, 16) { d ^ 1 } else { d };
                            write!(o, "|rec{:?}", a.record(d, bytes)).unwrap();
                        }
                        2 => a.bound(rng.pick(&[0u32, 1, 64, 4096, u32::MAX])),
                        _ => {
                            let r = a.step(&mut |t: Target, rect: [u32; 4], rows: &[u8]| {
                                write!(log, "{t:?}{rect:?}{:x};", h(rows)).unwrap();
                            });
                            write!(o, "|s{step}{r:?} {log}").unwrap();
                            log.clear();
                            if r == Ok(true) {
                                break;
                            }
                        }
                    }
                }
                write!(o, "\n{:?} {} {:?}", a.missing(), a.is_complete(), shelf.arrays()).unwrap();
                let stranger = rng.next();
                o.push_str(&run(|o| write!(o, "|{}", shelf.keep(stranger, [1, 1])).unwrap()));
                write!(o, " {} {:?} {:?}", shelf.ready(), shelf.kept(), shelf.entries()).unwrap();
                for e in shelf.entries().iter().take(6) {
                    write!(o, "|{:?} {:?} {:?}", shelf.find(e.handle, 0), shelf.placed(e.handle, 1), shelf.owners(e.handle)).unwrap();
                }
            }
        }
    };
}

client!(s, stock, stock_core, stock_gpu);
client!(k, kport, k_core, k_gpu);

fn run(f: impl FnOnce(&mut String)) -> String {
    let mut o = String::new();
    match catch_unwind(AssertUnwindSafe(|| f(&mut o))) {
        Ok(()) => o,
        Err(p) => {
            let text = p
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            // An out-of-bounds index is one result whatever its numbers:
            // Rust's slice panic, a K bounds trap, or the adapter's text for
            // a seeded reader that reads outside its record.
            let bounds = text.contains("out of range for slice")
                || text.contains("index out of bounds")
                || text.contains("BoundsTrap")
                || text == "a seeded reader indexed outside its record";
            let text = if bounds { "<index out of bounds>".to_string() } else { text };
            format!("{o}\nPANIC {text}")
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn digest(b: &[u8]) -> u64 {
    let mut x = stock_core::data::Hasher::new();
    x.bytes(b);
    x.finish()
}

#[derive(Default)]
struct Pools {
    picture: Vec<Vec<u8>>,
    sound: Vec<Vec<u8>>,
    model: Vec<Vec<u8>>,
    animated: Vec<Vec<u8>>,
    mips: Vec<Vec<u8>>,
    record: Vec<Vec<u8>>,
    catalogue: Vec<Vec<u8>>,
    bundle: Vec<Vec<u8>>,
    facts: Vec<Vec<u8>>,
}

fn find(row: &[u8], magic: &[u8]) -> Vec<usize> {
    (0..row.len().saturating_sub(magic.len() - 1)).filter(|&i| row[i..].starts_with(magic)).collect()
}

fn pools(vectors: &str) -> Pools {
    let mut p = Pools::default();
    let mut seen = std::collections::HashSet::new();
    for line in vectors.lines() {
        let Some((_, hx)) = line.split_once(' ') else { continue };
        let row: Vec<u8> = (0..hx.len() / 2).map(|i| u8::from_str_radix(&hx[2 * i..2 * i + 2], 16).unwrap()).collect();
        for (magic, kind) in [(&b"EXAR"[..], 0), (b"EXAC", 1), (b"EXASBND1", 2)] {
            for at in find(&row, magic) {
                let item = row[at..].to_vec();
                if item.len() > 1 << 16 || !seen.insert(item.clone()) {
                    continue;
                }
                match (kind, item.get(4), item.get(5)) {
                    (0, Some(1), _) => p.picture.push(item.clone()),
                    (0, Some(2), _) => p.sound.push(item.clone()),
                    (0, Some(5), Some(2)) => p.animated.push(item.clone()),
                    (0, Some(5), _) => p.model.push(item.clone()),
                    (0, Some(6), _) => p.mips.push(item.clone()),
                    (1, _, _) => p.catalogue.push(item.clone()),
                    (2, _, _) => p.bundle.push(item.clone()),
                    _ => {}
                }
                if kind == 0 {
                    p.record.push(item);
                }
            }
        }
    }
    // Facts are not in the record format; encode generated rows.
    let mut r = Rng(7);
    for n in 0..24usize {
        let rows: Vec<stock::Fact> = (0..n % 6)
            .map(|_| stock::Fact {
                handle: {
                    let x = r.next();
                    r.pick(&[0u64, 1, 2, 3, u64::MAX, x])
                },
                asked: r.pick(&[0u8, 1, 2, 4, 7, 8, 255]),
                frames: r.pick(&WORDS),
                width: r.pick(&WORDS),
                height: r.pick(&WORDS),
                ticks: r.pick(&WORDS),
            })
            .collect();
        p.facts.push(stock_core::data::encode(&stock::Facts::new(rows)));
    }
    p
}

// A bundle whose records carry their true digests, so that faults behind the
// digest check are reached.
fn fresh_bundle(r: &mut Rng, p: &Pools) -> Vec<u8> {
    let mut b = stock::bundle::AssetBundle { families: vec![], records: vec![] };
    let encs = [
        stock::model_picture::Encoding::Rgba8,
        stock::model_picture::Encoding::Astc4x4,
        stock::model_picture::Encoding::Astc8x8,
        stock::model_picture::Encoding::Bc7,
    ];
    for _ in 0..1 + r.below(3) {
        let mut cat = p.catalogue[r.below(p.catalogue.len())].clone();
        if r.chance(1, 2) {
            mutate(r, &mut cat, &p.catalogue);
        }
        b.families.push(stock::bundle::AssetFamily { encoding: r.pick(&encs), catalogue: cat });
    }
    for _ in 0..r.below(4) {
        let mut rec = p.record[r.below(p.record.len())].clone();
        if r.chance(1, 2) {
            mutate(r, &mut rec, &p.record);
        }
        b.records.push((digest(&rec), rec));
    }
    // Write the layout directly; the stock encoder refuses many of these.
    let mut out = b"EXASBND1".to_vec();
    out.push(b.families.len() as u8);
    for f in &b.families {
        out.push(f.encoding as u8);
        out.extend((f.catalogue.len() as u32).to_le_bytes());
        out.extend(&f.catalogue);
    }
    if r.chance(3, 4) {
        b.records.sort_by_key(|x| x.0);
    }
    out.extend((b.records.len() as u32).to_le_bytes());
    for (d, rec) in &b.records {
        out.extend(d.to_le_bytes());
        out.extend((rec.len() as u32).to_le_bytes());
        out.extend(rec);
    }
    match b.encode() {
        Ok(v) if r.chance(1, 2) => v,
        _ => out,
    }
}

fn main() {
    // FUZZ_TRACE=1 prints each panic's place, to find a difference's cause.
    if std::env::var_os("FUZZ_TRACE").is_some() {
        std::panic::set_hook(Box::new(|i| eprintln!("panic at {:?}: {i}", i.location())));
    } else {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let args: Vec<String> = std::env::args().collect();
    let vectors = std::fs::read_to_string(&args[1]).unwrap();
    let cases: u64 = args[2].parse().unwrap();
    let seed: u64 = args[3].parse().unwrap();
    let p = pools(&vectors);
    for (name, pool) in [
        ("picture", &p.picture),
        ("sound", &p.sound),
        ("model", &p.model),
        ("animated", &p.animated),
        ("mips", &p.mips),
        ("catalogue", &p.catalogue),
        ("bundle", &p.bundle),
    ] {
        assert!(!pool.is_empty(), "no {name} seeds in the vectors");
        eprintln!("seeds {name} {}", pool.len());
    }
    // Arrival scenarios: each catalogue with the corpus records its rows name.
    let by_digest: std::collections::HashMap<u64, Vec<u8>> = p.record.iter().map(|r| (digest(r), r.clone())).collect();
    let mut scenarios = vec![];
    for cat in &p.catalogue {
        if let Ok(c) = stock::catalogue::Catalogue::read(cat) {
            let recs: Vec<(u64, Vec<u8>)> = (0..c.len())
                .filter_map(|i| c.entry(i))
                .filter_map(|e| by_digest.get(&e.digest).map(|r| (e.digest, r.clone())))
                .collect();
            if !recs.is_empty() {
                scenarios.push((cat.clone(), recs));
            }
        }
    }
    eprintln!("seeds arrival {}", scenarios.len());
    let names = [
        "picture", "sound", "catalogue", "variants", "mips", "model", "animated", "owned", "bundle", "facts", "writers",
        "names", "arrival",
    ];
    let mut totals = vec![0u64; names.len()];
    let mut spent = vec![std::time::Duration::ZERO; names.len()];
    let mut outcome = vec![std::collections::BTreeMap::<String, u64>::new(); names.len()];
    let mut r = Rng(seed);
    for case in 0..cases {
        for (entry, name) in names.iter().enumerate() {
            // Arrival runs a whole state machine per case: a tenth as many.
            if *name == "arrival" && case % 10 != 0 {
                continue;
            }
            let mut input: Vec<u8>;
            let started = std::time::Instant::now();
            let (a, b) = match *name {
                "picture" | "sound" | "catalogue" => {
                    let pool = match *name {
                        "picture" => &p.picture,
                        "sound" => &p.sound,
                        _ => &p.catalogue,
                    };
                    input = if r.chance(1, 16) { p.record[r.below(p.record.len())].clone() } else { pool[r.below(pool.len())].clone() };
                    if case > 0 {
                        mutate(&mut r, &mut input, pool);
                    }
                    let seed = if r.chance(1, 4) { 1 + r.below(25) } else { 0 };
                    input.insert(0, seed as u8);
                    let body = &input[1..];
                    let state = r.0;
                    let a = run(|o| match *name {
                        "picture" => s::picture(body, seed, o),
                        "sound" => s::sound(body, seed, o),
                        _ => s::catalogue(body, seed, &mut Rng(state), o),
                    });
                    let b = run(|o| match *name {
                        "picture" => k::picture(body, seed, o),
                        "sound" => k::sound(body, seed, o),
                        _ => k::catalogue(body, seed, &mut Rng(state), o),
                    });
                    r.next();
                    (a, b)
                }
                "variants" | "mips" | "model" | "animated" | "owned" | "facts" => {
                    let pool = match *name {
                        "variants" => &p.catalogue,
                        "mips" => &p.mips,
                        "model" => &p.model,
                        "facts" => &p.facts,
                        _ => &p.animated,
                    };
                    input = if r.chance(1, 16) && *name != "facts" {
                        p.record[r.below(p.record.len())].clone()
                    } else {
                        pool[r.below(pool.len())].clone()
                    };
                    if case > 0 {
                        mutate(&mut r, &mut input, pool);
                    }
                    let f = |c: bool, b: &[u8], o: &mut String| match (*name, c) {
                        ("variants", false) => s::variants(b, o),
                        ("variants", true) => k::variants(b, o),
                        ("mips", false) => s::mips(b, o),
                        ("mips", true) => k::mips(b, o),
                        ("model", false) => s::model(b, o),
                        ("model", true) => k::model(b, o),
                        ("animated", false) => s::animated(b, o),
                        ("animated", true) => k::animated(b, o),
                        ("owned", false) => s::owned(b, o),
                        ("owned", true) => k::owned(b, o),
                        ("facts", false) => s::facts(b, o),
                        _ => k::facts(b, o),
                    };
                    (run(|o| f(false, &input, o)), run(|o| f(true, &input, o)))
                }
                "bundle" => {
                    input = if r.chance(1, 2) { fresh_bundle(&mut r, &p) } else { p.bundle[r.below(p.bundle.len())].clone() };
                    if case > 0 && r.chance(1, 2) {
                        mutate(&mut r, &mut input, &p.bundle);
                    }
                    (run(|o| s::bundle(&input, o)), run(|o| k::bundle(&input, o)))
                }
                "writers" => {
                    let state = r.next();
                    input = state.to_le_bytes().to_vec();
                    (run(|o| s::writers(&mut Rng(state), o)), run(|o| k::writers(&mut Rng(state), o)))
                }
                "names" => {
                    let parts = ["tiles/world.png", "#", "oak", "", "é", "\u{0}", "##", "a#b#c", "x".repeat(r.below(70)).leak()];
                    let mut text = String::new();
                    for _ in 0..r.below(5) {
                        text.push_str(parts[r.below(parts.len())]);
                    }
                    if r.chance(3, 4) && !text.contains('#') {
                        let at = r.below(text.len() + 1);
                        if text.is_char_boundary(at) {
                            text.insert(at, '#');
                        }
                    }
                    if r.chance(1, 8) {
                        text.push(char::from_u32(r.below(0x11_0000) as u32).unwrap_or('\u{fffd}'));
                    }
                    input = text.clone().into_bytes();
                    (run(|o| s::names(&text, o)), run(|o| k::names(&text, o)))
                }
                _ => {
                    let (cat, recs) = &scenarios[r.below(scenarios.len())];
                    let mut cat = cat.clone();
                    if r.chance(1, 6) {
                        mutate(&mut r, &mut cat, &p.catalogue);
                    }
                    let state = r.next();
                    input = cat.clone();
                    (run(|o| s::arrival(&cat, recs, &mut Rng(state), o)), run(|o| k::arrival(&cat, recs, &mut Rng(state), o)))
                }
            };
            totals[entry] += 1;
            spent[entry] += started.elapsed();
            let class = a.split(|c: char| c == ' ' || c == '|' || c == '\n').next().unwrap_or("").chars().take(24).collect::<String>();
            // A panic's class is its first words with any hex number masked,
            // so that one message about many assets stays one class.
            let class = if let Some(i) = a.find("PANIC") {
                let text: String = a[i + 6..].chars().take(40).collect();
                let masked: Vec<String> = text
                    .split(' ')
                    .map(|w| if w.starts_with("0x") { "0x*".to_string() } else { w.to_string() })
                    .collect();
                format!("panic:{}", masked.join(" "))
            } else if class.starts_with('E') {
                class
            } else {
                "ok".to_string()
            };
            *outcome[entry].entry(class).or_default() += 1;
            if a != b {
                println!("DIFFERENCE entry={name} case={case} seed={seed}");
                println!("input {}", hex(&input));
                println!("rust  {a}");
                println!("k     {b}");
                std::process::exit(1);
            }
        }
    }
    for (i, name) in names.iter().enumerate() {
        eprintln!("time {name} {:.3}s", spent[i].as_secs_f64());
        let classes: Vec<String> = outcome[i].iter().map(|(k, v)| format!("{k}={v}")).collect();
        // Tab-separated: an outcome class can hold spaces (a panic's text).
        println!("{name}\t{}\t{}", totals[i], classes.join("\t"));
    }
    println!("total {}", totals.iter().sum::<u64>());
}
