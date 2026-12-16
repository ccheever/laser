include!("fault.rs");
include!("payload.rs");
include!("tables.rs");
include!("attempt.rs");
include!("pause.rs");
include!("example.rs");
include!("text.rs");
include!("error_vectors.rs");
include!("state.rs");
include!("capsule.rs");
include!("codec.rs");
include!("archive.rs");
include!("recording.rs");
include!("atoms.rs");
include!("search.rs");
include!("keeper.rs");
#[allow(dead_code)]
#[path = "cases.rs"]
mod cases;
use exact_game_data::Hasher;
use exact_game_replay::Capsule;
use std::fmt::Write;

fn vector(kind: &str, data: &[u8]) {
    let mut line = String::from(kind);
    line.push(' ');
    for byte in data {
        write!(line, "{byte:02x}").unwrap();
    }
    println!("{line}");
}
fn envelope(data: &[u8]) {
    let code = Capsule::decode(data)
        .err()
        .map_or(0, |e| e.code()[1..].parse::<u32>().unwrap());
    vector("envelope", &[&code.to_le_bytes()[..], data].concat());
}
fn digest(data: &[u8]) -> u64 {
    let mut h = Hasher::new();
    h.bytes(data);
    h.finish()
}
fn main() {
    let data = cases::valid().encode();
    let old = cases::unhex(include_str!("legacy-input.capsule.hex"));
    #[cfg(bench)]
    return bench(&old);
    faults();
    fingerprints();
    public_limits();
    envelope(&data);
    envelope(&old);
    envelope(&cases::cases()[0].bytes);
    let n = data.len();
    for end in [
        0,
        1,
        7,
        8,
        9,
        14,
        15,
        16,
        19,
        n - 16,
        n - 15,
        n - 12,
        n - 8,
        n - 2,
    ] {
        envelope(&data[..end]);
    }
    envelope(&[&data[..], &[1]].concat());
    let mut seed = 1327u64;
    for _ in 0..10 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut b = data.clone();
        b[seed as usize % n] ^= 1;
        envelope(&b);
    }
    for size in (0..18).chain([63, 64, 65, n - 15]) {
        vector(
            "digest",
            &[&digest(&data[..size]).to_le_bytes()[..], &data[..size]].concat(),
        );
    }
    for flag in [0, 1, 2] {
        for length in [0, 1, 7, 8, 9, 10] {
            let mut data = b"EX3CAP04".to_vec();
            data.extend(255u16.to_le_bytes());
            data.push(flag);
            data.extend((length as u32).to_le_bytes());
            data.resize(15 + length, 0);
            envelope(&data);
        }
    }
    for (tag, required) in [(30,true),(42,true),(42,false),(41,false),(40,false),(20,false),(22,false)] {
        structure(&cases::extra_tag(&data,tag,required));
    }
    for bytes in cases::boundary_parts(&data) {structure(&bytes);}
    view_vectors();
    codec_rows();
    archive::sample();
    queue_vectors();
    confirm_vectors();
    contracts::sample();
    atom_rows();
    directories(&cases::valid());
    directories(&Capsule::decode(&old).unwrap());
    variants(&cases::valid());
    variants(&Capsule::decode(&old).unwrap());
    pins();
    slots();
    claim::sample();
    sampled_rules::sample();
    attempt::sample();
    records(&cases::valid());
    records(&Capsule::decode(&old).unwrap());
    searches();
    errors();
    nested_errors();
    tokens();
    text_edges(&old);
    lines(&cases::valid());
    lines(&Capsule::decode(&old).unwrap());
    bad_lines();
    checkpoint_lines();
    example_cases();
    limits();
    state();
    for src in [&data, &old] {
        structure(src);
        vector("encode", src);
    }
    for c in cases::cases() {
        if !c.text && c.bytes.len() < 4096 {
            structure(&c.bytes);
        }
    }
    audit_rows();
    catalog_vectors();
    charge_vectors();
    confirmed_vectors();
    distinct_vectors();
    scalar_vectors();
    pack_vectors();
    inspection_vectors();
    block_vectors();
    line_state_vectors();
    payload_vectors();
}
// Benchmark excludes vector generation.
#[cfg(bench)]
include!("bench.rs");
fn records(c: &Capsule) {
    let mut prev = 0;
    let mut size = c.encode().len() as u64;
    for rec in c.records().iter().rev() {
        size -= 15 + if rec.hash.is_some() { 45 } else { 0 };
        for f in &rec.frames {
            size -= 19
                + f.events()
                    .iter()
                    .map(|e| exact_game_data::encode(e).len() as u64)
                    .sum::<u64>();
        }
    }
    for rec in c.records() {
        let mut frames = exact_game_data::Writer::new();
        for f in &rec.frames {
            use exact_game_replay::Frame::*;
            let tag = match f {
                Arguments { .. } => 21,
                Messages { .. } => 22,
                Player { player, .. } => 256 + player.0 as u16,
            };
            let mut payload = exact_game_data::Writer::new();
            payload.u64(f.ordinal());
            payload.len(f.events().len());
            for event in f.events() {
                payload.raw(&exact_game_data::encode(event));
                let mut v = tag.to_le_bytes().to_vec();
                v.extend(exact_game_data::encode(event));
                vector("event", &v);
            }
            frames.u16(tag);
            frames.bytes(payload.as_bytes());
        }
        let words = [
            prev,
            rec.tick.0,
            rec.hash.unwrap(),
            rec.emitted.unwrap(),
            rec.chain,
        ];
        let mut bytes = words
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        bytes.extend(frames.as_bytes());
        vector("chain", &bytes);
        prev = rec.chain;
        size += 60 + frames.as_bytes().len() as u64 + rec.frames.len() as u64;
    }
    assert_eq!(size, c.encode().len() as u64);
}
fn structure(data: &[u8]) {
    let code = Capsule::decode(data)
        .err()
        .map_or(0, |e| e.code()[1..].parse::<u32>().unwrap());
    vector("structure", &[&code.to_le_bytes()[..], data].concat());
}

fn fingerprints() {
    use exact_game_core::{InputKind, PointerPhase};
    use exact_game_data::{fnv1a, Named, Printed};
    for (name, rows) in [(InputKind::NAME, InputKind::PRINTS), (PointerPhase::NAME, PointerPhase::PRINTS)] {
        for tag in 0..=rows.len() as u32 {
            let mut w = exact_game_data::Writer::new();
            w.u64(fnv1a(name.as_bytes()));
            w.u32(tag);
            w.u64(rows.iter().find(|r| r.0 == tag).map_or(0, |r| r.1));
            vector("fingerprint", w.as_bytes());
        }
    }
}

fn public_limits() {
    use exact_game_replay::*;
    for (i, n) in [
        HASH_INTERVAL_CEILING, MAX_CAPSULE_BYTES as u64, HISTORY_CAP as u64,
        SPILL_BYTES as u64, CHECKPOINT_BYTES, POLICY_HASH_EVERY,
        CHECKPOINT_CAP as u64, CHECKPOINT_INTERVAL, MAX_CAPSULE_TEXT as u64,
    ].into_iter().enumerate() {
        let mut w = exact_game_data::Writer::new();
        w.u32(i as u32);
        w.u64(n);
        vector("publiclimit", w.as_bytes());
    }
}
fn audit_rows() {
    use exact_game_core::{development::reserved, InputEvent};
    // Original failing wires, plus the matching well-formed queue.
    let good = "01000000000000000000000000050000000e00000065786163742e6465762f74657374020000000102";
    for hex in [
        good.to_owned(),
        format!("{good}ff"),
        format!("02{}000000", &good[2..]),
        "03000000050000000000000000050000000e00000065786163742e6465762f7465737402000000010208000000000000000005000000000000".into(),
        "00000000".into(),
    ] {
        let bytes=cases::unhex(&hex);
        for delivery in [false, true] {
            let code = match exact_game_data::decode::<Vec<InputEvent>>(&bytes) {
                Err(_) => u32::MAX,
                Ok(list) if list.iter().any(reserved) => if delivery {760} else {761},
                Ok(_) => 0,
            };
            vector("pending",&[&code.to_le_bytes()[..],&[delivery as u8],&bytes].concat());
        }
    }
    for text in ["+001","0001","-001","ffff"] {
        let expected=u16::from_str_radix(text,16).map(u32::from).unwrap_or(65536);
        vector("radix",&[&expected.to_le_bytes()[..],text.as_bytes()].concat());
    }
}
