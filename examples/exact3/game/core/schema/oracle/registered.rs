// The recorder, save parser and lists are extracted from the pinned
// sources by the lead's fixtures. The generator controls only inputs.
#![allow(dead_code, private_interfaces, unused_imports)]
include!("scope.rs");
mod k {
    include!(env!("SCHEMA_ABI"));
}
mod save_reader;
mod camp {
    include!("table.rs");
    pub fn resource() -> &'static ResourceEntry {
        &list().resources[0]
    }
}
mod supplied {
    include!("resource_blob.rs");
    pub fn resources() -> &'static [ResourceEntry] {
        list().resources
    }
}
use exact_game_core::data::{self, DecodeError, Reader, Writer};

// Dump the input on the first mismatch, including errors inside a binding.
struct Input<T: std::fmt::Debug>(T);

impl<T: std::fmt::Debug> Drop for Input<T> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("input {:?}", self.0);
        }
    }
}

fn draw(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn resources(seed: &mut u64) -> [usize; 3] {
    let list = [
        camp::resource(),
        &supplied::resources()[0],
        &supplied::resources()[1],
    ];
    let wires = list.map(|entry| {
        let mut w = Writer::new();
        (entry.shape)().encode(&mut w);
        w.into_bytes()
    });
    let mut counts = [0; 3];
    for i in 0..1_000_000 {
        let j = i % 3;
        let entry = list[j];
        let pos = (draw(seed) % 8) as usize;
        let mut src = [0u8; 48];
        for chunk in src.chunks_exact_mut(8) {
            chunk.copy_from_slice(&draw(seed).to_le_bytes());
        }
        let count = if i % 17 == 0 {
            u32::MAX
        } else {
            (draw(seed) % 17) as u32
        };
        if j != 2 {
            src[pos..pos + 4].copy_from_slice(&count.to_le_bytes());
        }
        let src = &src[..pos + (draw(seed) % 41) as usize];
        let _case = Input((i, j, entry.id, pos, src));
        let mut reader = Reader::new(src);
        reader.take(pos).unwrap();
        let rust = (entry.decode)(&mut reader);
        let canonical = i % 2 == 0;
        let mut output = [0; 48];
        let answer = k::gc_schema_open_resource(
            (j + 1) as u32,
            entry.id,
            &wires[j],
            src,
            pos as u32,
            canonical,
            &mut output,
        )
        .unwrap();
        assert_eq!(answer.pos as usize, reader.position(), "{i}");
        match rust {
            Ok(value) => {
                assert_eq!(answer.code, 0);
                let mut w = Writer::new();
                value.encode(&mut w);
                let raw = &src[pos..reader.position()];
                assert_eq!(
                    &output[..raw.len()],
                    if canonical { w.as_bytes() } else { raw }
                );
            }
            Err(DecodeError::Invalid { at, what }) => {
                assert_eq!(what, "a count within the bytes");
                assert_eq!((answer.code, answer.at), (2, at as u32));
            }
            Err(DecodeError::End { at }) => assert_eq!((answer.code, answer.at), (1, at as u32)),
            Err(e) => panic!("{e:?}"),
        }
        counts[answer.code as usize] += 1;
    }
    counts
}

fn acquisitions(seed: &mut u64) -> [usize; 3] {
    let world = World {
        schema: Schema { columns: vec![] },
    };
    let mut counts = [0; 3];
    for _ in 0..50_000 {
        let history_seed = *seed;
        let mut rec = Recorder {
            world: &world,
            active: Cell::new(false),
            owner: Cell::new(None),
            wake: Cell::new(None),
            reads: RefCell::default(),
            outside: RefCell::default(),
            aborted: Cell::new(false),
            faults: 0,
        };
        let active = draw(seed) & 1 != 0;
        rec.active.set(active);
        let owned = draw(seed) & 1 != 0;
        rec.owner.set(owned.then_some(Entity {
            index: 9,
            generation: 4,
        }));
        let mut spill = [0u64; 3];
        let mut entries = [0u64; 60];
        let mut first = 0;
        let mut used = 0;
        for step in 0..20 {
            let slot = draw(seed) % 256;
            let tick = draw(seed) % 48;
            let key = draw(seed);
            rec.faults = if key & 4 == 0 { 1 << (10 + key % 7) } else { 0 };
            rec.wake.set(None);
            let request = match key % 6 {
                0 | 1 => {
                    let index = 9 + ((key >> 8) & 1);
                    let generation = 4 + ((key >> 10) & 1);
                    rec.row(
                        slot as usize,
                        Entity {
                            index: index as u32,
                            generation: generation as u32,
                        },
                    );
                    (17, slot, index, generation)
                }
                2 => {
                    rec.record(Dependency::Resource(tick as usize));
                    (4, tick, 0, 0)
                }
                3 => {
                    rec.record(Dependency::Look(key, slot));
                    (16, 3, key, slot)
                }
                4 => {
                    rec.record(Dependency::Tick);
                    (16, 7, 0, 0)
                }
                _ => {
                    let read = Read {
                        recorder: Some(&rec),
                        world: &world,
                    };
                    read.before(Tick(tick));
                    (6, 15, tick, 0)
                }
            };
            let (op, x, y, z) = request;
            let _case = Input((history_seed, step, active, owned, rec.faults, request, first,
                               spill, used, entries));
            let result = k::gc_schema_record(
                active,
                owned,
                9,
                4,
                rec.faults,
                first,
                used,
                op,
                x,
                y,
                z,
                &mut spill,
                &mut entries,
            )
            .unwrap();
            let bank = if active { &rec.reads } else { &rec.outside }.borrow();
            assert_eq!(result.code, 0);
            assert_eq!(result.first, bank.first);
            for (i, &word) in spill.iter().enumerate() {
                assert_eq!(word, bank.own.get(i).copied().unwrap_or(0));
            }
            assert_eq!(result.count as usize, bank.other.len());
            assert_eq!(result.deadline != u32::MAX, rec.wake.get().is_some());
            for (i, dep) in bank.other.iter().enumerate() {
                let triple = match *dep {
                    Dependency::Row(slot, index) => [0, slot as u64, index as u64],
                    Dependency::Resource(slot) => [2, slot as u64, 0],
                    Dependency::Look(a, b) => [3, a, b],
                    Dependency::Tick => [7, 0, 0],
                    Dependency::Before((hi, lo)) => [10, (u64::from(hi) << 32) | u64::from(lo), 0],
                    _ => panic!(),
                };
                assert_eq!(triple, entries[3 * i..3 * i + 3]);
            }
            if result.deadline != u32::MAX {
                assert!(matches!(
                    bank.other[result.deadline as usize],
                    Dependency::Before(_)
                ));
                counts[2] += 1;
            } else if used != result.count {
                counts[1] += 1;
            } else {
                counts[0] += 1;
            }
            first = result.first;
            used = result.count;
        }
    }
    counts
}

// The generated saves vary the header, lengths and order of resource IDs.
// Refuse unrecognised diagnostics, including workspace errors.
fn refusal(r: &k::GcSchemaSection) -> exact_game_core::LoadError {
    use exact_game_core::LoadError;
    let at = r.at as usize;
    match r.code {
        1 => LoadError::NotASave,
        2 => LoadError::Version { saved: r.version },
        3 => LoadError::Decode(DecodeError::End { at }),
        4 => {
            let what = match r.why {
                2 => "a length within the bytes",
                3 => "a count within the bytes",
                9 => "a count whose entries fit in the remaining bytes",
                10 => "resources in increasing id order; write each resource once in id order",
                _ => panic!("unexpected reason {}", r.why),
            };
            LoadError::Decode(DecodeError::Invalid { at, what })
        }
        7 => LoadError::DuplicateResource { id: r.detail },
        _ => panic!("unexpected refusal {}", r.code),
    }
}

fn saves(seed: &mut u64) -> [usize; 3] {
    let mut counts = [0; 3];
    for i in 0..1_000_000 {
        let mut w = Writer::new();
        w.raw(b"EXACT3GS");
        w.u32(3 + i % 3);
        w.u64(draw(seed));
        w.u64(draw(seed));
        w.u32(60);
        w.u64(exact_game_core::CHANCE_ID);
        w.u8(0);
        let a = draw(seed) % 16;
        let b = draw(seed) % 16;
        w.len(1);
        w.u64(a);
        w.u8(0);
        w.u8(3);
        w.len(2);
        for id in [a, b] {
            w.u64(id);
            w.u8(0);
            w.u8(3);
        }
        w.u64(draw(seed));
        w.u64(draw(seed));
        for _ in 0..8 {
            let n = draw(seed) % 9;
            w.bytes(&draw(seed).to_le_bytes()[..n as usize]);
        }
        w.u64(draw(seed));
        w.len(0);
        let raw = w.as_bytes();
        let src = if i % 7 == 0 {
            &raw[..(draw(seed) as usize) % raw.len()]
        } else {
            raw
        };
        let resource = i % 2 == 0;
        let id = if i % 5 == 1 { b } else { a };
        let _case = Input((i, resource, id, src));
        let r = k::gc_schema_section(
            src,
            id,
            resource,
            false,
            0,
            &[3],
            &mut [0; 9],
            &mut [0; 96],
            &mut [],
        )
        .unwrap();
        match save_reader::Parsed::read(src) {
            Ok(p) => {
                assert_eq!(r.version, p.version);
                let (entries, values) = if resource {
                    (&p.resources, &p.resource_values)
                } else {
                    (&p.columns, &p.column_rows)
                };
                if let Some(ix) = entries.iter().position(|row| row.id == id) {
                    assert_eq!(
                        (r.code, r.storage, r.tick, r.outbox),
                        (0, 0, p.tick, p.digest)
                    );
                    assert_eq!(
                        &src[r.start as usize..(r.start + r.length) as usize],
                        values[ix].as_ref()
                    );
                    counts[0] += 1;
                } else {
                    assert_eq!(r.code, 20);
                    counts[1] += 1;
                }
            }
            Err(error) => {
                let actual = refusal(&r);
                assert_eq!(actual, error);
                assert_eq!(actual.to_string(), error.to_string());
                assert_eq!((r.start, r.length), (0, 0));
                counts[2] += 1;
            }
        }
    }
    counts
}

fn main() {
    let mut seed = 0x5ca1_ab1e_1d5e_1234;
    let fault = std::env::args().nth(1).unwrap_or_default();
    if !fault.is_empty() {
        identities(&mut seed, &fault);
        return;
    }
    println!("{:?}", resources(&mut seed));
    println!("{:?}", acquisitions(&mut seed));
    println!("{:?}", saves(&mut seed));
    println!("{:?}", identities(&mut seed, ""));
}

// Compare both the core derive descriptor and the registered store path
// with Identity's real Data implementation, including every short prefix.
fn identities(seed: &mut u64, fault: &str) -> [usize; 3] {
    use exact_game_core::{Identity, data::Data};
    let mut wire = Writer::new();
    let shape = Identity::shape();
    shape.encode(&mut wire);
    let data::Shape::Record(record) = shape else { panic!() };
    let mut counts = [0; 3];
    for i in 0..1_000_000 {
        let mut bytes = [0; 24];
        for chunk in bytes.chunks_exact_mut(8) {
            chunk.copy_from_slice(&draw(seed).to_le_bytes());
        }
        let len = if i % 2 == 0 { 16 } else { (draw(seed) % 25) as usize };
        let src = &bytes[..len];
        let _case = Input((i, src));
        let mut dst = [0; 24];
        let mut row = [0; 24];
        let mut got = k::GcSchemaDecoded::default();
        if fault != "skip-row" {
            got = k::gc_schema_declared(wire.as_bytes(), &[u32::MAX; 3], src,
                record.id, 16, &[8, 64, 1088], 1, &mut [0; 256], &mut [], &mut row).unwrap();
        }
        let mut derived = k::GdrResult::default();
        if fault != "skip-identity" {
            derived = k::gc_schema_identity(src, &mut dst).unwrap();
        }
        if fault == "alter-row" { row[0] ^= 1; }
        if fault == "alter-identity" { dst[0] ^= 1; }
        let (code, at, why) = match data::decode::<Identity>(src) {
            Ok(value) => {
                let expected = data::encode(&value);
                assert_eq!(&dst[..derived.pos as usize], expected);
                assert_eq!(&row[..got.written as usize], expected);
                (0, 0, 0)
            }
            Err(DecodeError::End { at }) => (1, at as u32, 0),
            Err(DecodeError::Invalid { at, what: "the end of the value" }) => (2, at as u32, 5),
            other => panic!("{other:?}"),
        };
        assert_eq!((got.code, derived.code), (code, code));
        if code != 0 {
            assert_eq!(got.written, 0);
            assert_eq!((got.at, got.why), (at, why));
            assert_eq!((derived.at, derived.why), (at, why));
        }
        counts[code as usize] += 1;
    }
    counts
}
