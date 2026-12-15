#![allow(dead_code, unused_imports)]
use exact_game_core::*;
#[path = "cues.rs"]
mod cues;
include!("caps.rs");
include!("deep.rs");
#[path = "lz.rs"]
mod lz;

fn main() {
    blocks();
    values();
    traces();
    println!("pub fn test_gc_delivery_names() -> bool:");
    for (i, kind) in [
        cues::RANG,
        cues::ECHOED,
        CueKind::named(""),
        CueKind::named("鐘\0🎵"),
    ]
    .into_iter()
    .enumerate()
    {
        let bytes: String = kind.name.bytes().map(|b| format!("\\x{b:02x}")).collect();
        println!("\tlet k{i}=gc_cue_kind_named(b\"{bytes}\")");
        println!("\tif k{i}.valid!=1 or k{i}.id!={}: return false", kind.id);
    }
    println!("\tlet bad=gc_cue_kind_named(b\"abc\\xff\")");
    println!("\treturn bad.valid==0 and bad.id==0");
}

mod sim {
    pub use exact_game_core::Lifetime;
}
#[path = "outbox.rs"]
mod reference;

#[derive(Default)]
struct Trace {
    state: reference::Outbox,
    wire: Vec<u8>,
}
impl Trace {
    fn item(&mut self, data: &[u8]) {
        self.wire.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
        self.wire.extend(data);
    }
    fn finish(&mut self, steps: u64) {
        self.wire.extend(steps.to_le_bytes());
        self.wire.extend(self.state.digest.to_le_bytes());
        self.wire
            .extend(u32::try_from(self.state.messages.len()).unwrap().to_le_bytes());
        self.wire
            .extend(u32::try_from(self.state.cues.len()).unwrap().to_le_bytes());
    }
    fn cue(&mut self, tick: u64, kind: u64, source: Option<Entity>, bytes: &[u8], mode: u8) {
        let mut steps = 0;
        self.state.cue(
            (Tick(tick), kind, source),
            bytes.to_vec(),
            ((mode == 2, mode == 3), &mut steps),
        );
        self.wire.push(mode);
        self.item(&data::encode(self.state.cues.last().unwrap()));
        self.finish(steps);
    }
    fn msg(&mut self, tick: u64, topic: &str, bytes: &[u8]) {
        self.state.message(reference::Message {
            tick: Tick(tick),
            topic: topic.into(),
            payload: bytes.to_vec(),
        });
        self.wire.push(0);
        self.item(&data::encode(self.state.messages.last().unwrap()));
        self.finish(0);
    }
    fn drain(&mut self, through: u64, discard: bool) {
        self.wire.push(if discard { 5 } else { 4 });
        self.wire.extend(through.to_le_bytes());
        if discard {
            self.state.discard(through);
        } else {
            let (m, c) = self.state.take(through);
            self.item(&data::encode(&m));
            self.item(&data::encode(&c));
        }
        self.finish(0);
    }
    fn snapshot(&mut self) {
        self.state = self.state.clone();
        self.wire.push(6);
        self.finish(0);
    }
    fn save(&self, name: &str) {
        let bytes: String = self.wire.iter().map(|b| format!("\\x{b:02x}")).collect();
        println!("pub fn test_gc_delivery_{name}() -> bool:");
        println!("\treturn gc_delivery_replay(b\"{bytes}\")");
        std::fs::write(format!("{name}.bin"), &self.wire).unwrap();
    }
}

fn traces() {
    let a = cues::RANG.id;
    let b = cues::ECHOED.id;
    let max = Some(Entity {
        index: u32::MAX,
        generation: u32::MAX,
    });
    for mode in 1..=3 {
        let mut t = Trace::default();
        t.drain(0, false);
        t.msg(0, "", &[]);
        t.cue(1, a, None, &[], mode);
        t.cue(1, a, max, &[255], mode);
        t.cue(
            1,
            a,
            Some(Entity {
                index: u32::MAX,
                generation: 1,
            }),
            &[0],
            mode,
        );
        t.drain(1, false);
        t.msg(1, "鐘\0🎵", &[0, 255, 1]);
        t.cue(1, a, None, &[5], mode);
        t.cue(1, b, max, &[5], mode);
        t.snapshot();
        t.cue(1, a, max, &[4], mode);
        t.msg(2, "kept", &[6]);
        t.cue(2, a, max, &[2], mode);
        t.drain(2, false);
        t.cue(2, a, max, &[1], mode);
        t.drain(2, true);
        t.msg(u64::MAX, "last", &[9]);
        t.cue(u64::MAX, u64::MAX, None, &[0], mode);
        t.drain(u64::MAX, true);
        t.cue(u64::MAX, u64::MAX, None, &[0], mode);
        t.drain(u64::MAX, false);
        t.save(&format!("mixed_{mode}"));
    }
    let mut x = 0x973b6c8a134f7171u64;
    for batch in 0..6 {
        let mut t = Trace::default();
        for i in 0..39 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let source = Some(Entity {
                index: (x % 5) as u32,
                generation: (x % 3) as u32,
            });
            let body = x.to_le_bytes();
            t.cue(
                0,
                if x & 1 == 0 { a } else { b },
                source,
                &body[..(x % 9) as usize],
                1,
            );
            if i % 7 == 0 {
                t.msg(0, "x", &body);
            }
        }
        t.snapshot();
        t.cue(0, a, None, &[99], 1);
        t.drain(1, false);
        t.save(&format!("seed_{batch}"));
    }
}

fn bytes(b: &[u8]) -> String {
    b.iter().map(|x| format!("\\x{x:02x}")).collect()
}

fn values() {
    fn check<T: Data>(i: usize, payload: &[u8], bits: u64) {
        let mut shape = data::Writer::new();
        let schema = T::shape();
        let mut caps = Vec::new();
        capacities(&schema, &mut caps);
        schema.encode(&mut shape);
        let message = Message {
            tick: Tick(1),
            topic: "".into(),
            payload: payload.to_vec(),
        };
        let cue = Cue {
            key: CueKey {
                tick: Tick(1),
                kind: 0,
                source: None,
                n: 0,
            },
            payload: payload.to_vec(),
        };
        let code = |result: Result<T, data::DecodeError>| match result {
            Ok(_) => (0, 0, 0),
            Err(data::DecodeError::End { at }) => (1, at, 0),
            Err(data::DecodeError::Invalid { at, what }) => (
                2,
                at,
                match what {
                    "a bool" => 1,
                    "a length within the bytes" => 2,
                    "a count within the bytes" => 3,
                    "UTF-8" => 4,
                    "the end of the value" => 5,
                    _ => panic!("{what}"),
                },
            ),
            Err(data::DecodeError::TooLong { capacity, len }) => (6, capacity, len),
            Err(e) => panic!("{e}"),
        };
        let status = code(message.value::<T>());
        assert_eq!(code(cue.value::<T>()), status);
        let (c, at, why) = status;
        println!("pub fn test_gc_delivery_value_{i}() -> bool:");
        println!("\treturn gc_delivery_value_check(shape: b\"{}\", payload: b\"{}\", caps: b\"{}\", code: {c}, at: {at}, why: {why}, bits: {bits})",bytes(shape.as_bytes()),bytes(payload),bytes(&caps));
    }
    check::<bool>(0, &[1], 1);
    check::<bool>(1, &[3], 0);
    check::<u32>(2, &[255, 0, 0, 128], 0x800000ff);
    check::<u32>(3, &[1, 2, 3], 0);
    check::<u32>(4, &[1, 2, 3, 4, 5], 0);
    check::<String>(5, &[1, 0, 0, 0, 255], 0);
    check::<Option<Entity>>(
        6,
        &data::encode(&Some(Entity {
            index: 123,
            generation: 456,
        })),
        0,
    );

    check::<Vec<u8>>(7, &[2, 0, 0, 0, 1], 0);
    check::<Vec<u32>>(8, &[1, 0, 0, 0, 42], 0);
    check::<[bool; 3]>(9, &[2], 0);
    check::<Vec<[bool; 2]>>(10, &[1, 0, 0, 0, 3], 0);
    check::<Option<Vec<bool>>>(11, &[1, 2, 0, 0, 0, 1, 0], 0);
    check::<String>(12, &[2, 0, 0, 0, 255], 0);
    check::<Option<u64>>(13, &[2, 1], 0);
    check::<[(); 5]>(14, &[], 0);
    check::<f64>(15, &0x7ff0000000000011u64.to_le_bytes(), 0x7ff0000000000011);
    check::<Vec<u8>>(16, &[255, 255, 255, 255], 0);
    check::<[bool; 0]>(17, &[1], 0);
    check::<data::Seq<bool, 1>>(18, &[2, 0, 0, 0], 0);
    check::<data::Seq<bool, 2>>(19, &[2, 0, 0, 0, 1], 0);
    check::<data::Seq<bool, 2>>(20, &[2, 0, 0, 0, 1, 0], 0);
    check::<data::Seq<(), 2>>(21, &[2, 0, 0, 0], 0);
    check::<data::Str<1>>(22, &[2, 0, 0, 0, 65, 66], 0);
    check::<data::Str<1>>(23, &[2, 0, 0, 0, 255, 66], 0);
    check::<data::Str<2>>(24, &[2, 0, 0, 0, 65, 66], 0);
    check::<Vec<data::Str<0>>>(25, &[1, 0, 0, 0, 1, 0, 0, 0, 65], 0);
    check::<Option<data::Seq<bool, 1>>>(26, &[1, 1, 0, 0, 0, 2], 0);
    check::<[data::Str<1>; 2]>(27, &[0, 0, 0, 0, 2, 0, 0, 0, 65, 66], 0);
    check::<Option<Vec<u32>>>(28, &[0], 0);
    check::<O64<u8>>(29, &[0], 0);
    check::<O65<u8>>(30, &[0], 0);
    check::<O64<u8>>(31, &[&[1u8; 64][..], &[42]].concat(), 0);
    check::<O65<u8>>(32, &[&[1u8; 65][..], &[42]].concat(), 0);
    check::<O65<u8>>(33, &[1; 65], 0);
    check::<O65<u8>>(34, &[&[1u8; 64][..], &[2]].concat(), 0);

    let mut t = Trace::default();
    t.msg(1, "one", &[3]);
    t.cue(1, 9, None, &[2], 1);
    t.cue(
        1,
        9,
        Some(Entity {
            index: 2,
            generation: 1,
        }),
        &[1],
        1,
    );
    t.state.cues[0].key.n = u32::MAX;
    let prior = t.state.digest;
    let m = data::encode(&t.state.messages);
    let c = data::encode(&t.state.cues);
    t.snapshot();
    t.cue(1, 9, None, &[4], 1);
    println!("pub fn test_gc_delivery_restore() -> bool:");
    println!("\treturn gc_delivery_restore_test(msg: b\"{}\", cue: b\"{}\", prior: {}, digest: {}, n: {})", bytes(&m), bytes(&c), prior, t.state.digest, t.state.cues[2].key.n);
}

// Exercise both sides of the LZ offset cutoff without committing a
// 64 KiB string literal. K reconstructs the sparse input, Rust supplies
// the entire expected compressed stream.
fn blocks() {
    use std::fmt::Write;
    let mut text = String::new();
    for distance in [65534, 65535, 65536] {
        let mut input = vec![0; distance + 50];
        input[..4].copy_from_slice(b"abcd");
        input[distance..distance + 4].copy_from_slice(b"abcd");
        let packed = lz::compress(&input).unwrap();
        assert_eq!(lz::decompress(&packed).unwrap(), input);
        writeln!(text, "pub fn test_gc_delivery_distance_{distance}() -> bool:").unwrap();
        writeln!(text, "\treturn gc_delivery_distance(distance: {distance}, expected: b\"{}\")", bytes(&packed)).unwrap();
    }

    let mut cases = Vec::new();
    let mut add = |data: Vec<u8>| {
        let packed = lz::compress(&data);
        let status = u32::from(packed.is_none());
        let packed = packed.unwrap_or_default();
        for (op, src, want) in [(b'c', &data, &packed), (b'd', &packed, &data)] {
            if op == b'd' && packed.is_empty() {
                continue;
            }
            cases.push(op);
            for value in [src.len() as u32, status, 0, want.len() as u32] {
                cases.extend(value.to_le_bytes());
            }
            cases.extend(src);
            cases.extend(want);
        }
    };
    for prefix in [14, 15, 16, 68, 269, 270, 271] {
        let input = (0..560).map(|i| ((i % prefix) * 73 + i % prefix / 256) as u8).collect();
        add(input);
    }
    for tail in [12, 13, 19, 20, 24, 25] {
        let mut input = vec![0; 512];
        input[512-tail..].fill(1);
        add(input);
    }
    let mut seed = 0x6d879020u32;
    let mut noise = vec![0; 512];
    for byte in &mut noise {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        *byte = seed as u8;
    }
    for n in [0, 75, 76, 77, 78, 79, 80] {
        let mut input = noise.clone();
        input[..n].fill(0);
        add(input);
    }
    writeln!(text, "pub fn test_gc_delivery_extra_blocks() -> bool:").unwrap();
    writeln!(text, "\tvar dst: FixedArray[u8, 560]=fixed_new()").unwrap();
    writeln!(text, "\treturn gc_replay_blocks(data: b\"{}\", edit dst: dst.as_mut_slice())", bytes(&cases)).unwrap();
    std::fs::write("edges.lsrk", text).unwrap();
}
