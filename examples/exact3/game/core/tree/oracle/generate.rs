// The oracle imports the original Links declaration (with its derive) and
// relation body. Meter only observes the original work counter. The
// adapter's Links has no derive: its Data is codec.rs over K.
use exact_game_core::{
    data::{self, DecodeError, Reader, Wire},
    Data, Entity,
};
use std::cell::Cell;
mod k {
    #![allow(dead_code, unused_imports)]
    include!("abi/tree.rs");
}
struct World {
    hier: Meter,
}
struct Meter(Cell<u64>);
struct Work {
    checked: u64,
}
impl Meter {
    fn count(&self, f: impl FnOnce(&mut Work)) {
        let mut work = Work { checked: 0 };
        f(&mut work);
        self.0.set(work.checked);
    }
}
include!("original_relation.rs");
fn unpack(id: u64) -> Entity {
    Entity {
        index: id as u32,
        generation: (id >> 32) as u32,
    }
}
mod candidate {
    use super::*;
    include!("candidate_relation.rs");
}
fn random(state: &mut u64) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 16) as u32
}
fn main() {
    let mut seed = 0x93f1_7acb_f034_665d;
    let mut accepted = [0usize; 2];
    let mut refused = [0usize; 2];
    let mut input = Vec::new();
    let mut fields = Vec::new();
    let reference = World {
        hier: Meter(Cell::new(0)),
    };
    let other = World {
        hier: Meter(Cell::new(0)),
    };
    for trial in 0..1_000_000 {
        let mut tags = vec![0, 1, 2, 3, 4];
        let mut wire = Wire::default();
        if trial % 3 != 0 {
            for j in 1..5 {
                tags.swap(j, random(&mut seed) as usize % (j + 1));
            }
            match trial % 11 {
                0 => tags.truncate(trial % 5),
                1 => tags[trial % 5] = (trial / 11 % 256) as u32,
                2 => tags.push(tags[0]),
                3 => tags[1] = u32::MAX,
                _ => {}
            }
            wire.record(data::fnv1a(b"exact.links"), &tags);
        }
        // At entry 0 one row is decoded through a single run. At entry
        // 1 generate the entire multi-run column, including malformed headers.
        for entry in 0..2 {
            input.clear();
            let runs = if entry == 0 { 1 } else { random(&mut seed) % 8 };
            let mut rows = 0;
            input.extend_from_slice(&runs.to_le_bytes());
            for i in 0..runs {
                let len = if entry == 0 { 1 } else { random(&mut seed) % 4 };
                let index = if i + 1 == runs && trial % 17 == 0 {
                    u32::MAX - len
                } else {
                    i * 9
                };
                input.extend_from_slice(&index.to_le_bytes());
                input.extend_from_slice(&len.to_le_bytes());
                rows += len;
            }
            let start = input.len();
            fields.clear();
            for _ in 0..rows {
                for _ in &tags {
                    fields.push(input.len());
                    let some = random(&mut seed) & 1;
                    input.push(some as u8);
                    if some == 1 {
                        for _ in 0..2 {
                            input.extend_from_slice(&random(&mut seed).to_le_bytes());
                        }
                    }
                }
            }
            match trial % 7 {
                0 if !fields.is_empty() => {
                    let pos = fields[random(&mut seed) as usize % fields.len()];
                    input[pos] = (trial / 7) as u8;
                }
                1 => input.truncate(start + random(&mut seed) as usize % (input.len() - start + 1)),
                2 if entry == 1 => input.truncate(random(&mut seed) as usize % start),
                3 if entry == 1 => input[..4].copy_from_slice(&u32::MAX.to_le_bytes()),
                4 => input.push(0xff),
                _ => {}
            }
            let mut a = Reader::evolving(&input, &wire);
            let mut b = Reader::evolving(&input, &wire);
            reference.hier.0.set(0);
            other.hier.0.set(0);
            let expected = relation(&reference, &mut a);
            let got = candidate::relation(&other, &mut b);
            if got != expected
                || a.position() != b.position()
                || reference.hier.0.get() != other.hier.0.get()
            {
                panic!("trial {trial} entry {entry} tags {tags:?} input {input:?} expected {expected:?} at {} work {}, got {got:?} at {} work {}",a.position(),reference.hier.0.get(),b.position(),other.hier.0.get());
            }
            if got.is_ok() {
                accepted[entry] += 1;
            } else {
                refused[entry] += 1;
            }
        }
    }
    for i in 0..2 {
        println!("{} {}", accepted[i], refused[i]);
    }
    codec_trials();
    matrix_trials();
}

// Data for Links and WorldMatrix: the adapter's codec.rs over K, on its
// own copies of the two types, against the original derives. Each trial
// decodes and skips the same bytes on both sides and compares the value
// or the refusal and the reader's position; a value both accept is
// written again by each and the bytes compared.
mod candidate_codec {
    #![allow(dead_code)]
    use super::k;
    use exact_game_core::Entity;
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Links {
        parent: Option<Entity>,
        prev: Option<Entity>,
        next: Option<Entity>,
        first: Option<Entity>,
        last: Option<Entity>,
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct WorldMatrix(pub [[f32; 4]; 4]);
    pub fn row(l: &Links) -> [Option<Entity>; 5] {
        [l.parent, l.prev, l.next, l.first, l.last]
    }
    pub fn make(r: [Option<Entity>; 5]) -> Links {
        let [parent, prev, next, first, last] = r;
        Links { parent, prev, next, first, last }
    }
    include!("candidate_codec.rs");
}

fn row(l: &Links) -> [Option<Entity>; 5] {
    [l.parent, l.prev, l.next, l.first, l.last]
}

fn random_entity(seed: &mut u64) -> Entity {
    let pick = |seed: &mut u64| match random(seed) % 4 {
        0 => u32::MAX,
        1 => 0,
        _ => random(seed),
    };
    Entity { index: pick(seed), generation: pick(seed) }
}

fn retired_value(kind: usize, seed: &mut u64) -> Vec<u8> {
    let n = random(seed) as usize % 5;
    match kind {
        0 => data::encode(&(random(seed) as u8)),
        1 => data::encode(&(0..n).map(|i| (b'a' + i as u8) as char).collect::<String>()),
        2 => data::encode(&(random(seed) % 2 == 0).then(|| random(seed))),
        3 => data::encode(&random_entity(seed)),
        4 => data::encode(&(0..n).map(|_| random(seed) as u16).collect::<Vec<u16>>()),
        _ => data::encode(&(0..n).map(|_| (random(seed) % 2 == 0).then(|| random(seed) as u8)).collect::<Vec<Option<u8>>>()),
    }
}

fn retired_shape(kind: usize) -> data::Shape {
    match kind {
        0 => u8::shape(),
        1 => String::shape(),
        2 => <Option<u32>>::shape(),
        3 => Entity::shape(),
        4 => <Vec<u16>>::shape(),
        _ => <Vec<Option<u8>>>::shape(),
    }
}

fn codec_trials() {
    use data::WireField;
    assert_eq!(format!("{:?}", Links::shape()), format!("{:?}", candidate_codec::Links::shape()));
    let mut seed = 0x6c69_6e6b_7321_c0de;
    let (mut accepted, mut refused) = (0usize, 0usize);
    let links = data::fnv1a(b"exact.links");
    for trial in 0..1_000_000usize {
        // A third read in place; the rest through a plan of saved fields:
        // reordered, cut short, with an unknown or repeated tag, or with
        // retired fields of six shapes between them.
        let planned = trial % 3 != 0;
        let mut plan: Vec<(u32, usize)> = (0..5).map(|t| (t, 0)).collect();
        if planned {
            for j in 1..5 {
                plan.swap(j, random(&mut seed) as usize % (j + 1));
            }
            match trial % 13 {
                0 => plan.truncate(trial % 6),
                1 => plan[trial % 5].0 = 5 + (trial / 13 % 8) as u32,
                2 => plan.push(plan[0]),
                3..=7 => {
                    for _ in 0..1 + random(&mut seed) % 3 {
                        let at = random(&mut seed) as usize % (plan.len() + 1);
                        plan.insert(at, (u32::MAX, random(&mut seed) as usize % 6));
                    }
                }
                _ => {}
            }
        }
        let mut wire = Wire::default();
        if planned {
            let fields: Vec<WireField> = plan
                .iter()
                .map(|&(tag, kind)| match tag {
                    u32::MAX => WireField { tag: 100 + kind as u32, skip: Some(retired_shape(kind)) },
                    _ => WireField { tag, skip: None },
                })
                .collect();
            wire.record_fields(links, &fields).unwrap();
        }
        let mut input = Vec::new();
        let mut starts = Vec::new();
        for &(tag, kind) in &plan {
            starts.push(input.len());
            if tag == u32::MAX {
                input.extend(retired_value(kind, &mut seed));
            } else {
                let e = (random(&mut seed) % 2 == 0).then(|| random_entity(&mut seed));
                input.extend(data::encode(&e));
            }
        }
        match trial % 7 {
            0 if !starts.is_empty() => {
                let at = starts[random(&mut seed) as usize % starts.len()];
                if at < input.len() {
                    input[at] = (trial / 7) as u8;
                }
            }
            1 => input.truncate(random(&mut seed) as usize % (input.len() + 1)),
            2 if !input.is_empty() => {
                let at = random(&mut seed) as usize % input.len();
                input[at] ^= random(&mut seed) as u8 | 1;
            }
            3 => input.push(random(&mut seed) as u8),
            _ => {}
        }
        let (mut a, mut b) = (Reader::evolving(&input, &wire), Reader::evolving(&input, &wire));
        let expected = Links::decode(&mut a).map(|l| row(&l));
        let got = candidate_codec::Links::decode(&mut b).map(|l| candidate_codec::row(&l));
        // A refused plan leaves the reader where no caller reads it.
        let place = expected.is_ok() || !planned;
        if got != expected || (place && a.position() != b.position()) {
            panic!("codec trial {trial} plan {plan:?} input {input:?} expected {expected:?} at {}, got {got:?} at {}", a.position(), b.position());
        }
        let (mut a, mut b) = (Reader::evolving(&input, &wire), Reader::evolving(&input, &wire));
        let (x, y) = (Links::skip(&mut a), candidate_codec::Links::skip(&mut b));
        let place = x.is_ok() || !planned;
        if x != y || (place && a.position() != b.position()) {
            panic!("codec skip {trial} plan {plan:?} input {input:?} expected {x:?} at {}, got {y:?} at {}", a.position(), b.position());
        }
        match expected {
            Ok(r) => {
                let l = Links { parent: r[0], prev: r[1], next: r[2], first: r[3], last: r[4] };
                assert_eq!(data::encode(&l), data::encode(&candidate_codec::make(r)), "codec write {trial}");
                accepted += 1;
            }
            Err(_) => refused += 1,
        }
    }
    println!("{accepted} {refused}");
}

fn matrix_trials() {
    use exact_game_core::WorldMatrix;
    assert_eq!(format!("{:?}", WorldMatrix::shape()), format!("{:?}", candidate_codec::WorldMatrix::shape()));
    let mut seed = 0x6d61_7472_6978_0f32;
    let (mut accepted, mut refused) = (0usize, 0usize);
    let special = [0u32, 0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0x7fc0_0001, 0xffa0_0000, 1, 0x0080_0000];
    for trial in 0..1_000_000usize {
        let bits: [u32; 16] = std::array::from_fn(|_| match random(&mut seed) % 3 {
            0 => special[random(&mut seed) as usize % special.len()],
            _ => random(&mut seed) ^ random(&mut seed) << 16,
        });
        let m = std::array::from_fn(|i| std::array::from_fn(|j| f32::from_bits(bits[i * 4 + j])));
        let written = data::encode(&WorldMatrix(m));
        assert_eq!(written, data::encode(&candidate_codec::WorldMatrix(m)), "matrix write {trial}");
        let mut input: Vec<u8> = if trial % 2 == 0 { written } else { bits.iter().flat_map(|b| b.to_le_bytes()).collect() };
        match trial % 5 {
            0 => input.truncate(random(&mut seed) as usize % 65),
            1 => input.push(random(&mut seed) as u8),
            _ => {}
        }
        let (mut a, mut b) = (Reader::new(&input), Reader::new(&input));
        let expected = WorldMatrix::decode(&mut a).map(|m| m.0.map(|r| r.map(f32::to_bits)));
        let got = candidate_codec::WorldMatrix::decode(&mut b).map(|m| m.0.map(|r| r.map(f32::to_bits)));
        if got != expected || a.position() != b.position() {
            panic!("matrix trial {trial} input {input:?} expected {expected:?} at {}, got {got:?} at {}", a.position(), b.position());
        }
        let (mut a, mut b) = (Reader::new(&input), Reader::new(&input));
        let (x, y) = (WorldMatrix::skip(&mut a), candidate_codec::WorldMatrix::skip(&mut b));
        if x != y || a.position() != b.position() {
            panic!("matrix skip {trial} input {input:?} expected {x:?} at {}, got {y:?} at {}", a.position(), b.position());
        }
        if expected.is_ok() { accepted += 1 } else { refused += 1 }
    }
    println!("{accepted} {refused}");
}
