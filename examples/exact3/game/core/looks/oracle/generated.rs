// Standalone differential against the unmodified core rlib. The private
// walker is extracted verbatim beside this source by the check driver.
use exact_game_core::{
    data,
    publish::{Names, PublicationRefusal},
    Owner,
};
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("LOOKS_ABI"));
}
mod borrowed {
    include!(concat!(env!("LOOKS_WORK"), "/borrowed.rs"));
}
mod original {
    use super::*;
    include!(concat!(env!("LOOKS_WORK"), "/original_limit.rs"));
    pub(super) fn check(shape: &data::Shape, b: &[u8]) -> Option<PublicationRefusal> {
        publication_limit(shape, b)
    }
}
include!(concat!(env!("LOOKS_WORK"), "/adapter_limit.rs"));

include!("wide.rs");
include!("float.rs");
include!("codec.rs");
include!("shape.rs");
mod reader;
include!("adapter/log.rs");

struct Seed(u64);
impl Seed {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as u32
    }
    fn choose(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
}

fn field(name: &'static str, shape: data::Shape) -> data::Field {
    data::Field {
        name,
        shape,
        tag: 1,
        default: None,
    }
}
fn payload(seed: &mut Seed, i: usize, bytes: &mut Vec<u8>) -> data::Shape {
    use data::{Cap, Shape::*};
    let mut shape = match i % 18 {
        0 => Bool,
        1 => U8,
        2 => U16,
        3 => U32,
        4 => U64,
        5 => I8,
        6 => I16,
        7 => I32,
        8 => I64,
        9 => F32,
        10 => F64,
        11 | 12 => Str(if i % 2 == 0 { Cap::NONE } else { Cap(4) }),
        13 | 14 => Seq(Box::new(U8), if i % 2 == 0 { Cap::NONE } else { Cap(3) }),
        15 => Array(Box::new(Option(Box::new(Bool))), 2),
        16 => Array(Box::new(U32), 0),
        _ => Array(Box::new(U16), 3),
    };
    match &shape {
        Str(cap) | Seq(_, cap) => {
            let limit = if cap.0 == u32::MAX {
                if matches!(shape, Str(_)) {
                    4096
                } else {
                    256
                }
            } else {
                cap.0
            };
            let n = [0, 1, limit - 1, limit, limit + 1, u32::MAX, seed.next()][seed.choose(7)];
            bytes.extend(n.to_le_bytes());
            if n <= limit {
                bytes.resize(4 + n as usize, seed.next() as u8);
            }
        }
        I64 | U64 => {
            let m = 1u64 << 53;
            let n = [
                0,
                m - 1,
                m,
                m + 1,
                0u64.wrapping_sub(m),
                1u64 << 63,
                u64::MAX,
                (u64::from(seed.next()) << 32) | u64::from(seed.next()),
            ][seed.choose(8)];
            bytes.extend(n.to_le_bytes());
        }
        _ => {
            let size = match shape {
                Bool | U8 | I8 => 1,
                U16 | I16 => 2,
                U32 | I32 | F32 => 4,
                F64 => 8,
                Array(_, 0) => 0,
                Array(_, 2) => 2,
                _ => 6,
            };
            for _ in 0..size {
                bytes.push(seed.next() as u8);
            }
        }
    }
    for _ in 0..seed.choose(6) {
        shape = match seed.choose(5) {
            0 => {
                bytes.insert(0, 1);
                Option(Box::new(shape))
            }
            1 => Array(Box::new(shape), 1),
            2 => {
                bytes.splice(0..0, 1u32.to_le_bytes());
                Seq(Box::new(shape), Cap(1))
            }
            3 => {
                bytes.insert(0, 0);
                Record(data::Record {
                    id: 1,
                    name: "R",
                    retired: Default::default(),
                    fields: vec![
                        field("flag", Bool),
                        field(if i % 7 == 0 { "" } else { "inner" }, shape),
                    ],
                })
            }
            _ => {
                let tag = (i as u32 / 18) % 256;
                bytes.splice(0..0, tag.to_le_bytes());
                let variant = |tag, fields| data::Variant {
                    tag,
                    name: "V",
                    fields,
                    retired: Default::default(),
                    planned: Default::default(),
                };
                Enum(data::Enum {
                    id: 1,
                    name: "E",
                    variants: vec![
                        variant(256, vec![]),
                        variant(tag, vec![field("item", shape)]),
                    ],
                })
            }
        };
    }
    match seed.choose(6) {
        0 => bytes.truncate(seed.choose(bytes.len() + 1)),
        1 => bytes.push(seed.next() as u8),
        2 if !bytes.is_empty() => {
            let index = seed.choose(bytes.len());
            bytes[index] = seed.next() as u8;
        }
        _ => {}
    }
    shape
}

fn compare_log(seed: &mut Seed, i: usize) {
    let mut rows = [0u64; 32];
    let len = seed.choose(rows.len() + 1);
    let mut serial = if i % 2 == 0 { 0 } else { u64::MAX - 128 };
    let bound = serial + seed.choose(80) as u64;
    let log = &mut rows[..len];
    for row in log.iter_mut() {
        serial += seed.choose(4) as u64;
        *row = serial;
    }
    // Record the real partition_point probe order as well as the cut.
    // A speculative extra read can overflow at +1 on an expiring log.
    let indices: [usize; 32] = std::array::from_fn(|j| j);
    for expire in [false, true] {
        let mut probes = [0usize; 8];
        let mut n = 0;
        let expected = indices[..len].partition_point(|&j| {
            probes[n] = j;
            n += 1;
            if expire { log[j] + 1 < bound } else { log[j] <= bound }
        });
        let at = std::cell::Cell::new(0);
        let got = log_boundary(len, bound, expire, |j| {
            let k = at.get();
            assert_eq!(probes[k], j, "probe {i}: {log:?} bound={bound} expire={expire}");
            at.set(k + 1);
            log[j]
        });
        assert_eq!((got,at.get()), (expected,n), "cut {i}: {log:?} bound={bound} expire={expire}");
    }
    assert_eq!(next_counter(serial), serial + 1);
    assert_eq!(cursor_reset(serial, 0, bound), bound + 2 < serial);
}

fn main() {
    let mut operations = Seed(3861);
    let mut numeric = Seed(3861);
    assert_eq!(gc::gc_looks_until(true, 1, &[]).unwrap().status, 0);
    let mut seed = Seed(3861);
    let mut keys: Vec<&'static str> =
        vec!["", "\0", "a", "a\n", "🧩", "a\r\n", "€", "e\u{301}", "é"];
    for i in 0..4096 {
        let c = char::from_u32(seed.next() % 0x110000).unwrap_or('\0');
        keys.push(Box::leak(
            format!("{}{}{}", (i % 128) as u8 as char, c, i).into_boxed_str(),
        ));
    }
    let mut input = Vec::new();
    let mut words = [0; 6 + 32 * 6];
    let mut text = [0; 1024];
    let mut names = Names::default();
    let mut directory = borrowed::Names::default();
    let mut accepted = 0;
    let mut count = 0;
    let mut logs = Seed(3861);
    let mut floats = Seed(3861);
    let reader = reader::game();
    for i in 0..1_000_000 {
        compare_log(&mut logs, i);
        compare_floats(&mut floats, i);
        compare_dispatch(&mut operations, i);
        compare_codec(&mut numeric, i);
        input.clear();
        let shape = payload(&mut seed, i, &mut input);
        compare_shapes(&shape,i);
        reader::compare(reader.looks(),&shape,i);
        let expected = original::check(&shape, &input);
        let got = publication_limit(&shape, &input);
        assert_eq!(got, expected, "case {i} {shape:?} {input:?}");
        accepted += usize::from(got.is_none());

        let key = keys[seed.choose(keys.len())];
        input.clear();
        input.extend((key.len() as u32).to_le_bytes());
        input.extend(key.as_bytes());
        input.extend(seed.next().to_le_bytes());
        match i % 7 {
            0 => input.truncate(seed.choose(input.len())),
            1 => input[..4].copy_from_slice(&seed.next().to_le_bytes()),
            2 => input[4] = 255,
            3 => input.extend(seed.next().to_le_bytes()),
            _ => {}
        }
        let channel = if i % 7 == 4 { "\n" } else { key };
        let owner = Owner::Instance {
            scope: (0, 1),
            key: input.as_slice().into(),
        };
        let wanted = owner
            .ordered_ordinal(channel)
            .map_or(0, |x| 1u64 << 32 | u64::from(x));
        let answer = gc::gc_owner_ordered_ordinal(true, &input, channel.as_bytes()).unwrap();
        assert_eq!(answer, wanted, "case {i} {input:?} {channel:?}");

        if i % 32 == 0 {
            names = Names::default();
            directory = borrowed::Names::default();
            directory.reserve(32);
            words.fill(0);
            match (i / 32) % 3 {
                1 => {
                    names.seed_linear_search();
                    directory.seed_linear_search();
                    words[4] = 1;
                }
                2 => {
                    names.seed_withdrawal_rebuild();
                    directory.seed_withdrawal_rebuild();
                    words[4] = 2;
                }
                _ => {}
            }
        }
        names.insert(key, i);
        directory.insert(key,i);
        assert_eq!(directory.work(),names.work(),"{i} insert {key:?}");
        assert_eq!(
            gc::gc_publish_names_insert(&mut words, &mut text, key.as_bytes(), i as u64).unwrap(),
            1,
            "{i} {key:?}"
        );
        assert_eq!(words[2..4], names.work(), "{i} insert {key:?}");
        let query = if i % 3 == 0 {
            keys[seed.choose(keys.len())]
        } else {
            key
        };
        let got=directory.get(query);
        let hit = gc::gc_publish_names_get(&mut words, &mut text, query.as_bytes()).unwrap();
        assert!(hit <= 1);
        assert_eq!(
            (hit == 1).then_some(words[5] as usize),
            names.get(query),
            "{i} get {query:?}"
        );
        assert_eq!(words[2..4], names.work(), "{i} get {query:?}");
        assert_eq!(got,(hit==1).then_some(words[5] as usize),"{i} get {query:?}");
        assert_eq!(directory.work(),names.work(),"{i} get {query:?}");
        let remove = if i % 2 == 0 { query } else { "\t" };
        let hit = gc::gc_publish_names_remove(&mut words, &mut text, remove.as_bytes()).unwrap();
        assert!(hit <= 1);
        assert_eq!(
            (hit == 1).then_some(words[5] as usize),
            names.remove(remove),
            "{i} remove {remove:?}"
        );
        assert_eq!(words[2..4], names.work(), "{i} remove {remove:?}");
        assert_eq!(directory.remove(remove),(hit==1).then_some(words[5] as usize),"{i} remove {remove:?}");
        assert_eq!(directory.work(),names.work(),"{i} remove {remove:?}");
        input.push(0xff);
        assert!(std::str::from_utf8(&input).is_err());
        assert_eq!(
            gc::gc_looks_name_op(&mut words, &mut text, &input, (i % 3) as u32, 0).unwrap(),
            3,
            "{i} {input:?}"
        );
        count += 1;
    }
    let (length, lookups, probes) = wide_names();
    println!("{count} {accepted} {length} {lookups} {probes}");
}
