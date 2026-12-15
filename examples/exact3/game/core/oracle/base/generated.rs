// Scratch-only differential. source.rs points to the pinned Rust codec.
use exact_game_core::{data, Game, Identity, Input, Registration, RollKey, Sim, Tick, World};
include!("source.rs");
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("GC_ABI"));
}

const SEED: u64 = 0x827d_3b16_4c8f_a031;
struct Random(u64);
impl Random {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn fill(&mut self, v: &mut Vec<u8>, count: usize) {
        for _ in 0..count {
            v.push(self.next(256) as u8);
        }
    }
}

fn extension(bytes: &mut Vec<u8>, length: usize) {
    if length < 15 { return; }
    let mut extra = length - 15;
    while extra >= 255 {
        bytes.push(255);
        extra -= 255;
    }
    bytes.push(extra as u8);
}

// Build valid literal/match sequences first. Then damage a selected
// field, split a token or leave the block intact. Include every tag,
// long length extensions, empty tails, overlap, and maximal offsets.
fn block(r: &mut Random, i: usize, data: &mut Vec<u8>) {
    data.clear();
    data.extend_from_slice(&[0; 4]);
    let mut decoded = 0usize;
    let mut last_offset = None;
    for part in 0..1 + r.next(4) {
        let tag = if part == 0 { (i >> 4) as u8 } else { r.next(256) as u8 };
        let mut lit = (tag >> 4) as usize;
        let mut run = (tag & 15) as usize;
        if lit == 15 { lit += r.next(540); }
        if run == 15 { run += r.next(540); }
        if i % 16384 == 0 { lit = 65535; }
        if lit == 0 && decoded == 0 { lit = 1; }
        data.push((lit.min(15) * 16 + run.min(15)) as u8);
        extension(data, lit);
        r.fill(data, lit);
        decoded += lit;
        last_offset = Some(data.len());
        let offset = match i % 3 {
            0 => decoded.min(65535), 1 => 1, _ => 1 + r.next(decoded.min(65535)),
        };
        data.extend_from_slice(&(offset as u16).to_le_bytes());
        extension(data, run);
        decoded += run + 4;
    }
    let tail = r.next(300);
    data.push((tail.min(15) << 4) as u8);
    extension(data, tail);
    r.fill(data, tail);
    decoded += tail;
    data[..4].copy_from_slice(&(decoded as u32).to_le_bytes());
    let pos = last_offset.unwrap();
    match i % 16 {
        0..=4 => (),
        5 => data.truncate(r.next(data.len())),
        6 => data.truncate(pos + 1),
        7 => data[pos..pos+2].fill(0),
        8 => data[pos..pos+2].fill(255),
        9 => data[4] = (i >> 4) as u8,
        10 => data[4..].fill(255),
        11 => data[0] ^= 1,
        12 => data.extend_from_slice(&[255, 255]),
        13 => {
            data.truncate(4);
            let n = r.next(80);
            r.fill(data, n);
        }
        14 => {
            let size: u32 = [0, 1, 268435455, 268435456, 268435457, u32::MAX][r.next(6)];
            data[..4].copy_from_slice(&size.to_le_bytes());
        }
        _ => data.truncate(r.next(5)),
    }
}

fn compare(src: &[u8], decode: bool, out: &mut [u8], appended: &mut [u8], i: usize) -> u32 {
    let (status, at, expected) = if decode {
        match lz::decompress(src) {
            Ok(raw) => (0, 0, raw),
            Err(data::DecodeError::Invalid { at, what: "valid compact save section" }) => (2, at, Vec::new()),
            Err(e) => panic!("unexpected error {e:?} for {src:02x?}"),
        }
    } else {
        match lz::compress(src) {
            Some(data) => (0, 0, data),
            None => (1, 0, Vec::new()),
        }
    };
    let requested = if decode {
        src.get(..4).map(|p| u32::from_le_bytes(p.try_into().unwrap()))
            .filter(|&n| n <= 268435456).unwrap_or_default() as usize
    } else if src.len() >= 512 { src.len() - (src.len() >> 3) } else { 0 };
    // Headers near the decode cap are deliberately malformed. Their
    // offsets must agree even if the caller offers only a small loan.
    let size = requested.min(out.len());
    let capacity = gc::gc_section_capacity(src, decode);
    let direct = if decode {
        gc::gc_lz_decompress(src, &mut out[..size])
    } else {
        gc::gc_lz_compress(src, &mut out[..size])
    };
    let prefix = i % 17;
    appended[..prefix].fill(0xb7);
    let writer = gc::gc_section_append(src, &mut appended[..prefix+size], prefix as u32, decode);
    let same = |v: &gc::GcBlockResult, bytes: &[u8], skip: usize| {
        v.status == status && v.at as usize == at && v.length as usize == skip+expected.len()
            && bytes.get(skip..skip+expected.len()) == Some(expected.as_slice())
    };
    if !matches!(capacity, Ok(n) if n as usize == requested)
        || !matches!(&direct, Ok(v) if same(v, out, 0))
        || !matches!(&writer, Ok(v) if same(v, appended, prefix))
        || appended[..prefix].iter().any(|&v| v != 0xb7)
    {
        panic!("seed {SEED:#x}, case {i}, decode {decode}, Rust status={status} at={at} len={}, K direct={direct:?} append={writer:?} capacity={capacity:?}, input={src:02x?}", expected.len());
    }
    status
}

struct Garden;
impl Game for Garden {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn text_cases() -> [usize; 2] {
    let mut r = Random(SEED ^ 0x74657874);
    let mut counts = [0usize; 2];
    let mut bytes = Vec::new();
    let mut game = Sim::new::<Garden>((), SEED, Identity::default()).unwrap();
    game.edit(|world| {
        for i in 0..(1 << 20) {
            bytes.clear();
            let pieces = r.next(8);
            for _ in 0..pieces {
                let piece: &[u8] = match r.next(10) {
                    0 => b"\x00\n\r\t", 1 => "é".as_bytes(), 2 => "🐈".as_bytes(),
                    3 => "漢".as_bytes(), 4 => "e\u{301}".as_bytes(), 5 => b"\x7f",
                    6 => b"\xf4\x8f\xbf\xbf", 7 => b"\xc2\x80", 8 => b"\xe0\xa0\x80",
                    _ => b"growth",
                };
                bytes.extend_from_slice(piece);
            }
            match i % 8 {
                0 => bytes.push((i >> 3) as u8),
                1 => bytes.truncate(r.next(bytes.len()+1)),
                2 => bytes.extend_from_slice(&[0xed, 0xa0, 0x80]),
                3 => bytes.extend_from_slice(&[0xc0, 0x80]),
                4 => { let n = r.next(31); r.fill(&mut bytes, n); }
                5 => bytes.extend_from_slice(&[0xf4, 0x90, 0x80, 0x80]),
                _ => (),
            }
            assert_eq!(gc::gd_utf8(&bytes).unwrap(), std::str::from_utf8(&bytes).is_ok(),
                       "seed {SEED:#x}, UTF-8 {i}, input={bytes:02x?}");
            let key = gc::gc_name_words(&bytes).unwrap();
            let named = gc::gc_draw(SEED, i, 9, 3, 0, 0, &bytes, b"aim").unwrap();
            let purpose = gc::gc_draw(SEED, i, 9, 2, 0, 13, b"", &bytes).unwrap();
            let clock = gc::gc_clock_draw(SEED, 1, i, 2, 13, 9, true, true, false, &bytes).unwrap();
            let actual = ([key.kind, key.value], named.status, named.draw,
                          purpose.status, purpose.draw, clock.status, clock.draw);
            let expected = match std::str::from_utf8(&bytes) {
                Ok(s) => {
                    counts[0] += 1;
                    let a = world.roll_n_at(Tick(i), s, "aim", 9);
                    let b = world.roll_n_at(Tick(i), 13_u64, s, 9);
                    (s.words(), 0, a, 0, b, 0, b)
                }
                Err(_) => {
                    counts[1] += 1;
                    ([0, 0], 2, 0, 1, 0, 1, 0)
                }
            };
            assert_eq!(actual, expected, "seed {SEED:#x}, text {i}, input={bytes:02x?}");
        }
    });
    counts
}

fn main() {
    let mut r = Random(SEED);
    let mut data = Vec::new();
    let mut out = vec![0u8; 4 * (65535 + 558) + 300];
    let mut appended = vec![0u8; out.len()+16];
    let mut counts = [0usize; 4];
    for i in 0..(1 << 20) {
        block(&mut r, i, &mut data);
        let invalid = compare(&data, true, &mut out, &mut appended, i) == 2;
        counts[invalid as usize] += 1;
        data.clear();
        let size = match i % 16 {
            0 => 511, 1 => 512, 2 => 513, 3 => 4096, _ => r.next(1537),
        };
        let period = match i % 4 { 0 => 1, 1 => 1+r.next(257), _ => size };
        r.fill(&mut data, size.min(period));
        for j in data.len()..size {
            data.push(data[j-period]);
        }
        let raw = compare(&data, false, &mut out, &mut appended, i) == 1;
        counts[2 + raw as usize] += 1;
    }
    assert!(counts.iter().all(|n| *n > 0));
    let [valid, invalid] = text_cases();
    println!("{{\"seed\":\"{SEED:#x}\",\"valid_utf8\":{valid},\"invalid_utf8\":{invalid},\"decoded\":{},\"invalid\":{},\"compressed\":{},\"raw\":{}}}",
             counts[0], counts[1], counts[2], counts[3]);
}
