// The oracle imports the original Links declaration and relation body.
// Meter only observes the original work counter. The adapter has no derive.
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
}
