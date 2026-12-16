// Deterministic native differential. Stop on and print the first mismatch.
#![allow(dead_code, unused_imports)]
use data::{DecodeError, Seq, Str};
use exact_game_core::{data, Cue, CueKey, Data, Entity, Message, Tick};
include!("caps.rs");
include!("deep.rs");
mod detached {
    include!(env!("GC_DETACHED"));
}
mod pending {
    include!(env!("GC_PENDING"));
}
mod gc {
    include!(env!("GC_ABI"));
}
mod cursor;
mod lz;
mod bridge {
    include!(env!("GC_LZ"));
    pub fn hostile() {
        let (r, bytes) = loan(&[0, 0, 0, 16], true);
        assert_eq!(
            (r.status, r.at, bytes.len(), bytes.capacity()),
            (2, 4, 0, 1 << 20)
        );
    }
}
mod adapter {
    use super::{capacities, data, Cue, CueKey, Data, DecodeError, Entity, Message, Tick};
    include!(env!("GC_ADAPTER"));

    pub fn value<T: Data>(bytes: &[u8], i: usize) -> bool {
        declared::<T>(bytes, i, T::shape())
    }

    pub fn declared<T: Data>(bytes: &[u8], i: usize, declaration: data::Shape) -> bool {
        let mut w = data::Writer::new();
        declaration.encode(&mut w);
        let mut caps = vec![];
        capacities(&declaration, &mut caps);
        let shape = w.as_bytes();
        let mut nodes = vec![0; shape.len() * 8];
        let expected = data::decode::<T>(bytes).map(|_| bytes.len());
        for f in [gc::gc_message_value, gc::gc_cue_value] {
            let r = f(shape, bytes, &caps, &mut nodes)
                .unwrap_or_else(|e| panic!("{i} {shape:?} {bytes:?}: {e:?}"));
            let got = checked(r).map(|v| v.written as usize);
            assert_eq!(
                got, expected,
                "value {i} shape {shape:?} caps {caps:?} bytes {bytes:?}"
            );
            if expected.is_ok() && shape[0] < 11 {
                let mut word = [0; 8];
                word[..bytes.len()].copy_from_slice(bytes);
                // Decoding transports bits here, with no floating-point arithmetic.
                assert_eq!(r.ty, u64::from_le_bytes(word), "bits {i} {bytes:?}");
            }
        }
        expected.is_ok()
    }

    pub fn open(bytes: &[u8], cue: bool, i: usize) -> bool {
        let mut stream = vec![0; bytes.len()];
        let mut rows = vec![0; bytes.len()];
        let r = gc::gc_delivery_open(bytes, cue, &mut stream, &mut rows)
            .unwrap_or_else(|e| panic!("{i} {cue} {bytes:?}: {e:?}"));
        let got = checked(r).map(|v| v.tag as usize);
        macro_rules! compare {
            ($ty:ty, $project:ident) => {{
                let expected = data::decode::<Vec<$ty>>(bytes);
                assert_eq!(
                    got,
                    expected.as_ref().map(Vec::len).map_err(|e| e.clone()),
                    "open {i} {cue} {bytes:?}"
                );
                if let Ok(list) = expected {
                    assert_eq!(
                        &stream[..r.written as usize],
                        &bytes[4..],
                        "stream {i} {bytes:?}"
                    );
                    assert_eq!($project(bytes, r.tag), list, "project {i} {bytes:?}");
                    let mut at = 0;
                    for (j, item) in list.iter().enumerate() {
                        assert_eq!(rows[j], at, "row {i} {bytes:?}");
                        at += data::encode(item).len() as u32;
                    }
                }
            }};
        }
        if cue {
            compare!(Cue, project_cues);
        } else {
            compare!(Message, project_messages);
        }
        got.is_ok()
    }
}

struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn n(&mut self, limit: usize) -> usize {
        self.next() as usize % limit
    }
    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
    fn corrupt(&mut self, bytes: &mut Vec<u8>, first: usize) {
        let end = bytes.len();
        let at = first + self.n(end - first);
        match self.n(10) {
            0 => bytes.truncate(self.n(end)),
            1 => bytes.push(self.next() as u8),
            2 => bytes[at] = self.next() as u8,
            3 => bytes[at] ^= 1 << self.n(8),
            4 => bytes[at..end.min(at + 4)].fill(255),
            _ => (),
        }
    }
}

fn extend(out: &mut Vec<u8>, n: usize) {
    if n < 15 {
        return;
    }
    let mut extra = n - 15;
    while extra >= 255 {
        out.push(255);
        extra -= 255;
    }
    out.push(extra as u8);
}

fn block(g: &mut Random, i: usize) -> bool {
    let mut bytes = vec![0; 4];
    let mut expected = 0u32;
    for _ in 0..g.n(3) {
        let lit = 1 + g.n(19);
        let matched = g.n(300);
        bytes.push(((lit.min(15) << 4) | matched.min(15)) as u8);
        extend(&mut bytes, lit);
        bytes.extend(g.bytes(lit));
        expected += lit as u32;
        let distance = 1 + g.n(expected as usize);
        bytes.extend((distance as u16).to_le_bytes());
        extend(&mut bytes, matched);
        expected += 4 + matched as u32;
    }
    let tail = g.n(35);
    bytes.push((tail.min(15) << 4) as u8);
    extend(&mut bytes, tail);
    bytes.extend(g.bytes(tail));
    expected += tail as u32;
    if i % 17 == 0 {
        expected = u32::MAX;
    }
    if i % 19 == 0 {
        expected += (expected != u32::MAX) as u32;
    }
    bytes[..4].copy_from_slice(&expected.to_le_bytes());
    if i % 7 == 0 {
        bytes[4] = (i / 7) as u8;
    }
    g.corrupt(&mut bytes, 4);
    let want = lz::decompress(&bytes);
    let got = bridge::decompress(&bytes);
    assert_eq!(got, want, "LZ adapter {i} {bytes:?}");
    let mut dst = [0; 1024];
    let r =
        gc::gc_lz_decompress(&bytes, &mut dst).unwrap_or_else(|e| panic!("LZ {i} {bytes:?} {e:?}"));
    match want {
        Ok(data) => {
            assert_eq!(
                (r.status, r.at, &dst[..r.length as usize]),
                (0, 0, data.as_slice()),
                "LZ {i} {bytes:?}"
            );
            true
        }
        Err(DecodeError::Invalid { at, .. }) => {
            assert_eq!(
                (r.status, r.at as usize, r.length),
                (2, at, 0),
                "LZ {i} {bytes:?}"
            );
            false
        }
        other => panic!("LZ {i} {bytes:?} {other:?}"),
    }
}

// A detached transfer has frame offsets and no leading list count.
// Check that contract independently, including damage to the offsets.
fn capture<T: Data>(
    mail: &mut detached::host::Session,
    cue: bool,
    i: usize,
    frames: &[u8],
    offsets: &[u32],
) -> bool {
    let mut list = (offsets.len() as u32).to_le_bytes().to_vec();
    list.extend_from_slice(frames);
    let expected = data::decode::<Vec<T>>(&list).is_ok_and(|values| {
        let mut pos = 0;
        values.iter().zip(offsets).all(|(item, &at)| {
            let same = pos == at;
            pos += data::encode(item).len() as u32;
            same
        })
    });
    let (m, c, mr, cr): (&[u8], &[u8], &[u32], &[u32]) = if cue {
        (&[], frames, &[], offsets)
    } else {
        (frames, &[], offsets, &[])
    };
    let digest = !(i as u64);
    let got = mail
        .r#capture(0, 23, digest, m, c, mr, cr, false, 0)
        .unwrap_or_else(|e| panic!("capture {i} {cue} {frames:?} {offsets:?} {e:?}"));
    assert_eq!(got, expected, "capture {i} {cue} {frames:?} {offsets:?}");
    if got {
        let mut bytes = vec![0; frames.len()];
        let mut rows = vec![0; offsets.len()];
        let mut info = [0; 3];
        assert!(
            mail.r#mail_read(0, cue, false, &mut bytes, &mut rows, &mut info)
                .unwrap(),
            "read {i} {cue} {frames:?} {offsets:?}"
        );
        assert_eq!(
            info,
            [digest, offsets.len() as u64, frames.len() as u64],
            "counts {i} {cue} {frames:?}"
        );
        assert_eq!(bytes, frames, "frames {i} {cue} {offsets:?}");
        assert_eq!(rows, offsets, "offsets {i} {cue} {frames:?}");
        assert!(mail.r#finish(0, 23).unwrap(), "finish {i} {cue} {frames:?}");
    }
    got
}

fn stream(g: &mut Random, i: usize, cue: bool, mail: &mut detached::host::Session) -> (bool, bool) {
    let n = g.n(4);
    let mut bytes = (n as u32).to_le_bytes().to_vec();
    let mut offsets = Vec::new();
    for j in 0..n {
        offsets.push(bytes.len() as u32 - 4);
        let size = g.n(16);
        let payload = g.bytes(size);
        let tick = Tick(g.next());
        if cue {
            let source = (g.n(2) == 1).then(|| Entity {
                index: g.next() as u32,
                generation: g.next() as u32,
            });
            let key = CueKey {
                tick,
                kind: g.next(),
                source,
                n: j as u32,
            };
            bytes.extend(data::encode(&Cue { key, payload }));
        } else {
            let topic = ["", "🎵\0", "\r\n\t", "钟", "m"][g.n(5)].to_string();
            bytes.extend(data::encode(&Message {
                tick,
                topic,
                payload,
            }));
        }
    }
    if cue && n > 0 && i % 5 == 0 {
        bytes[20] = (i / 5) as u8;
    }
    g.corrupt(&mut bytes, 0);
    if n > 0 && i % 17 == 0 {
        offsets[(i / 17) % n] = u32::MAX;
    }
    let frames = bytes.get(4..).unwrap_or_default();
    let captured = if cue {
        capture::<Cue>(mail, cue, i, frames, &offsets)
    } else {
        capture::<Message>(mail, cue, i, frames, &offsets)
    };
    (adapter::open(&bytes, cue, i), captured)
}

fn typed(g: &mut Random, i: usize) -> bool {
    let n = g.n(10);
    let mut b = (n as u32).to_le_bytes().to_vec();
    b.extend(g.bytes(n));
    g.corrupt(&mut b, 0);
    use adapter::value;
    match i % 20 {
        0 => value::<String>(&b, i),
        1 => value::<Seq<bool, 4>>(&b, i),
        2 => value::<Str<5>>(&b, i),
        3 => value::<Vec<u8>>(&b, i),
        4 => adapter::declared::<Vec<()>>(
            &b,
            i,
            data::Shape::Seq(Box::new(<()>::shape()), data::Cap::NONE),
        ),
        5 => value::<[Option<u8>; 3]>(&b, i),
        6 => value::<Option<Vec<Str<3>>>>(&b, i),
        7 => value::<Vec<[bool; 2]>>(&b, i),
        8 => value::<Seq<(), 6>>(&b, i),
        9 => value::<Option<[u32; 2]>>(&b, i),
        10 => value::<O65<u8>>(
            &{
                let mut d = vec![1; g.n(66)];
                d.push([0, 1, (i / 20) as u8][g.n(3)]);
                if g.n(4) == 0 {
                    d.extend(b);
                }
                d
            },
            i,
        ),
        11 => value::<bool>(&[(i / 20) as u8], i),
        12 => value::<f32>(&g.bytes(4), i),
        13 => value::<f64>(&g.bytes(8), i),
        14 => value::<Option<u8>>(&[(i / 20) as u8, g.next() as u8], i),
        15 => value::<Vec<Option<()>>>(&b, i),
        16 => value::<[[u8; 0]; 3]>(&b, i),
        17 => value::<Entity>(&b, i),
        18 => value::<Vec<Option<[u8; 2]>>>(&b, i),
        _ => value::<Vec<Seq<u8, 2>>>(&b, i),
    }
}

fn main() {
    bridge::hostile();
    let seed = 0x73a1_ab00_dd33_4591;
    let mut g = Random(seed);
    let mut fields = Random(seed);
    let mut mail = detached::host::Session::new(1).unwrap();
    mail.create(0).unwrap();
    assert!(mail.r#mail_start(0, 23).unwrap());
    let mut counts = [[0usize; 2]; 11];
    for i in 0..1_000_000 {
        let k = block(&mut g, i);
        let (m, dm) = stream(&mut g, i, false, &mut mail);
        let (c, dc) = stream(&mut g, i, true, &mut mail);
        let t = typed(&mut g, i);
        let size = g.n(32);
        let name = g.bytes(size);
        let r = gc::gc_cue_kind_named(&name).unwrap();
        let valid = std::str::from_utf8(&name).is_ok();
        assert_eq!(
            (r.valid != 0, r.id),
            (valid, if valid { data::fnv1a(&name) } else { 0 }),
            "name {i} {name:?}"
        );
        let words = gc::gc_name_words(&name).unwrap();
        assert_eq!(
            (words.kind, words.value),
            (if valid { 3 } else { 0 }, r.id),
            "words {i} {name:?}"
        );
        let field = cursor::compare(&mut fields, i);
        for (j, ok) in [k, m, c, t, t, valid, valid, field, field, dm, dc]
            .into_iter()
            .enumerate()
        {
            counts[j][ok as usize] += 1;
        }
    }
    println!("seed {seed}");
    for (name, [bad, ok]) in [
        "lz",
        "open_message",
        "open_cue",
        "message_value",
        "cue_value",
        "name",
        "name_words",
        "message_read",
        "cue_read",
        "capture_message",
        "capture_cue",
    ]
    .into_iter()
    .zip(counts)
    {
        println!("{name} {ok} {bad}");
    }
}
