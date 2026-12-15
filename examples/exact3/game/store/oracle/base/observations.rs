#![allow(dead_code, unused_macros)]
include!(env!("STORE_INPUTS"));
use std::panic::{catch_unwind, AssertUnwindSafe};

fn emit(label: &str, values: &[u64]) {
    print!("{label}");
    for value in values {
        print!(",{},{}", *value as u32, value >> 32);
    }
    println!();
}

fn field(i: u64, get: fn(&mut PresentWork) -> &mut u64) {
    let mut a = PresentWork::default();
    let default = *get(&mut a);
    let b = a;
    *get(&mut a) = 17;
    emit("present", &[i, default, (a == b) as u64, (a == a) as u64]);
}

fn present(tag: u32) {
    println!("present_tags,{tag}");
}

fn counter(kind: Count, read: fn(&Counters) -> u64) {
    let w = Work::default();
    let alias = w.clone();
    let n = kind as u64 + 1;
    w.add(kind, n);
    let saved = alias.counters();
    alias.add(kind, u64::MAX - n);
    let refused = catch_unwind(AssertUnwindSafe(|| w.add(kind, 1))).is_err();
    let after = read(&w.counters());
    w.reset();
    alias.add(kind, 7);
    emit(
        "counter",
        &[
            kind as u64,
            n,
            read(&saved),
            refused as u64,
            after,
            read(&w.counters()),
        ],
    );
}

fn fault(f: Fault) {
    let w = Work::default();
    let accepted = catch_unwind(AssertUnwindSafe(|| w.inject(f))).is_ok();
    let first = w.fault(f);
    // No store or guard is constructed with this handle. Observe bits only.
    unsafe { w.inject_unsound(f) };
    w.inject(Fault::PageSpanWhole);
    let dest = Work::default();
    w.copy_mode(&dest);
    dest.reset();
    emit(
        "fault",
        &[
            f as u64,
            accepted as u64,
            first as u64,
            dest.fault(f) as u64,
            dest.fault(Fault::PageSpanWhole) as u64,
            dest.fault(Fault::ProbeEveryMark) as u64,
        ],
    );
}

fn stats(s: ColumnStats) {
    let projected = s.projected_64_row_bytes();
    emit(
        "stats",
        &[
            s.live_rows as u64,
            s.allocated_pages as u64,
            s.page_rows as u64,
            s.rows_written,
            s.row_bytes as u64,
            s.bytes_copied,
            s.pages_copied,
            s.copied_subpages_64,
            s.occupancy().to_bits() as u64,
            s.copy_amplification().to_bits() as u64,
            projected.is_some() as u64,
            projected.unwrap_or_default(),
        ],
    );
}

fn columns() {
    for rows in [64, 512] {
        let mut s = store(rows, 700);
        let _snapshot = s.capture();
        for i in [0, 3, 63, 64, 511, 512, 699] {
            s.require_mut::<Place>(s.at(i).unwrap()).0 += 1;
        }
        for st in s.column_stats() {
            stats(st);
        }
        s.reset_column_counters();
        for st in s.column_stats() {
            stats(st);
        }
    }
    let middle = (1_u64 << 63) + (1_u64 << 39);
    for (width, writes, copied) in [
        (1_usize, 1, middle - 1),
        (1, 1, middle),
        (1, 1, middle + 1),
        (1_usize << 32, 1_u64 << 32, u64::MAX),
        (u32::MAX as usize, u64::MAX, 1),
        (0, 1, 1),
        (8, u64::MAX, u64::MAX),
    ] {
        stats(ColumnStats {
            id: 0,
            name: "Place",
            class: Class::Saved,
            row_bytes: width,
            page_rows: 512,
            live_rows: 0,
            allocated_pages: 0,
            page_slots: 0,
            pages_copied: 1,
            bytes_copied: copied,
            rows_written: writes,
            copied_subpages_64: u64::MAX,
        });
    }
    let mut seed = 1183020;
    for i in 0..80 {
        let mut random = || super::next(&mut seed) as u64;
        let middle = (1_u64 << 63) + (1_u64 << 39);
        let copied = match i {
            0 => 0,
            1 => middle - 1,
            2 => middle,
            3 => middle + 1,
            4 => u64::MAX,
            _ => (random() << 32) | random(),
        };
        let width = [1, 40, 0, 8, 64][i % 5];
        stats(ColumnStats {
            id: 0,
            name: "Place",
            class: Class::Saved,
            row_bytes: width,
            page_rows: if i % 3 == 0 { 64 } else { 512 },
            live_rows: random() as usize,
            allocated_pages: if i == 0 { 0 } else { random() as usize },
            page_slots: 0,
            pages_copied: (i % 7) as u64,
            bytes_copied: copied,
            rows_written: if i % 7 == 0 {
                0
            } else if i % 6 == 0 {
                u64::MAX
            } else {
                random()
            },
            copied_subpages_64: if i % 9 == 0 { u64::MAX } else { i as u64 % 5 },
        });
    }
}

fn identity() {
    let Shape::Record(record) = Entity::shape() else {
        unreachable!()
    };
    let mut names = record.name.as_bytes().to_vec();
    let mut parts = vec![
        names.len() as u32,
        record.fields.len() as u32,
        record.retired.0.len() as u32,
    ];
    for field in &record.fields {
        names.extend_from_slice(field.name.as_bytes());
        let kind = match field.shape {
            Shape::U32 => 3,
            _ => panic!("unexpected field {field:?}"),
        };
        parts.extend([
            field.tag,
            kind,
            field.default.is_some() as u32,
            names.len() as u32,
        ]);
    }
    assert!(names.len() <= 24);
    names.resize(24, 0);
    print!("schema");
    for bytes in names.chunks_exact(4) {
        print!(",{}", u32::from_le_bytes(bytes.try_into().unwrap()));
    }
    for part in parts {
        print!(",{part}");
    }
    println!();

    for (index, generation) in [
        (0, 0),
        (9, 2),
        (0, u32::MAX),
        (u32::MAX, u32::MAX),
        (0x10203040, 0x90807060),
    ] {
        let e = Entity { index, generation };
        let mut w = Writer::new();
        e.encode(&mut w);
        let text = e.to_string();
        let mut bytes = [0u8; 24];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        let words = |at| u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
        let Shape::Record(shape) = Entity::shape() else {
            unreachable!()
        };
        for size in 0..=8 {
            let mut r = Reader::new(&w.as_bytes()[..size]);
            let (got, error) = match Entity::decode(&mut r) {
                Ok(x) => (x, u64::MAX),
                Err(DecodeError::End { at }) => (Entity::default(), at as u64),
                _ => unreachable!(),
            };
            emit(
                "entity",
                &[
                    index as u64,
                    generation as u64,
                    u64::from_le_bytes(w.as_bytes().try_into().unwrap()),
                    text.len() as u64,
                    words(0),
                    words(8),
                    words(16),
                    shape.id,
                    size as u64,
                    got.index as u64,
                    got.generation as u64,
                    error,
                    r.position() as u64,
                ],
            );
        }
    }
    for (a, b, key, index) in [
        (7, 7, 7, 0),
        (1, 7, 7, 1),
        (1, 2, 3, 1),
        (7, 1, 1, u32::MAX),
        (1, 7, 1, 42),
    ] {
        let lookup = catch_unwind(|| {
            listed_slot(
                &[(ListId(a), 4), (ListId(b), 9)],
                ListId(key),
                index,
                "Place",
            )
        });
        let value = match lookup {
            Ok(n) => n as u64,
            Err(cause)
                if cause
                    .downcast_ref::<String>()
                    .is_some_and(|s| s.contains("does not register")) =>
            {
                4294967296
            }
            Err(cause) => {
                assert!(cause.downcast_ref::<&str>().unwrap().contains("overflow"));
                4294967297
            }
        };
        emit("list", &[a, b, key, index as u64, value]);
    }
}

fn distances() {
    for n in [
        0.0,
        -0.0,
        9.0,
        10.5,
        -12.0,
        1e-30,
        1e30,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ] {
        for bad_point in [true, false] {
            let s = store(64, 1);
            let (x, y) = if bad_point { (n, 0.0) } else { (9.75, n) };
            let result = catch_unwind(AssertUnwindSafe(|| {
                s.query::<&Speed>().nearest([x, 1.0], |_| [y, 2.0]);
            }));
            let (reason, key) = match result {
                Ok(()) => (
                    0,
                    format!("{:?}", Rounded::new((x - y) * (x - y) + 1.0))
                        .strip_prefix("Rounded(")
                        .unwrap()
                        .strip_suffix(')')
                        .unwrap()
                        .parse::<i32>()
                        .unwrap() as u32,
                ),
                Err(cause) => {
                    let msg = cause.downcast_ref::<String>().unwrap();
                    assert!(msg.contains("finite"));
                    (if msg.contains("point") { 1 } else { 2 }, 0)
                }
            };
            println!("distance,{},{},{reason},{key}", x.to_bits(), y.to_bits());
        }
    }
}

fn walks() {
    for rows in [64, 512] {
        for n in [0, 1, 100, 700] {
            let s = store(rows, n);
            for by_walk in [false, true] {
                if by_walk {
                    s.work().inject(Fault::TieByOrder);
                }
                for seed in 0..=if n == 700 { 10 } else { 1 } {
                    s.work().permute((seed != 0).then_some(seed));
                    let w = Work::default();
                    s.work().copy_mode(&w);
                    let mut q = s.query::<&Place>();
                    let visit = q.iter().map(|(e, _)| e.index).collect::<Vec<_>>();
                    for greatest in [false, true] {
                        let result = if greatest {
                            q.max_by_key(|p| p.0 % 7)
                        } else {
                            q.min_by_key(|p| p.0 % 7)
                        };
                        let winner = result.map_or(u32::MAX, |(e, p)| {
                            assert_eq!(e.index, p.0);
                            e.index
                        });
                        let ties = s.work().ties();
                        let other = ties.first().map_or(u32::MAX, |(_, a, b, _)| {
                            assert_eq!(a.index, winner);
                            b.index
                        });
                        assert!(ties.len() <= 1);
                        print!(
                            "walk,{n},{},{},{winner},{other},{seed}",
                            greatest as u32,
                            w.fault(Fault::TieByOrder) as u32
                        );
                        for pair in visit.chunks(2) {
                            print!(",{}", pair[0] | (pair.get(1).copied().unwrap_or(0) << 16));
                        }
                        println!();
                    }
                }
            }
        }
    }
}

#[path = "../holds/advice.rs"]
mod advice;
#[path = "../holds/observations.rs"]
mod holds;
#[path = "../life/observations.rs"]
mod life;
#[path = "../page/observations.rs"]
mod page;
#[path = "../slots/observations.rs"]
mod slots;
#[path = "../page/table.rs"]
mod table;
#[path = "../ties/observations.rs"]
mod ties;
#[path = "../paged/observations.rs"]
mod paged;
#[path = "../query/observations.rs"]
mod query;
#[path = "../save/observations.rs"]
mod save;
pub fn all() {
    observations();
    identity();
    columns();
    distances();
    walks();
    page::trace();
    slots::trace();
    holds::trace();
    life::trace();
    query::trace();
    advice::trace();
    save::trace();
    paged::trace();
    table::trace();
    table::layouts();
    ties::trace();
    entity_order();
    table::markers();
    table::windows();
    wide_stats();
    charges();
}

fn entity_order() {
    use std::hash::{Hash, Hasher};
    #[derive(Default)]
    struct Trace(Vec<u32>);
    impl Hasher for Trace {
        fn write_u32(&mut self, word: u32) { self.0.push(word); }
        fn write(&mut self, _: &[u8]) { panic!("expected a pair of integer writes"); }
        fn finish(&self) -> u64 { unreachable!() }
    }
    let default = Entity::default();
    let mut input = vec![default];
    for index in [0, 1, u32::MAX / 2, u32::MAX] {
        for generation in [0, 1, 1 << 31, u32::MAX] {
            input.push(Entity { index, generation });
        }
    }
    for a in &input {
        let mut trace = Trace::default();
        a.hash(&mut trace);
        let [first, second]: [u32; 2] = trace.0.try_into().unwrap();
        for b in &input {
            let order = match a.cmp(b) {
                std::cmp::Ordering::Less => 0,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Greater => 2,
            };
            assert_eq!(a.partial_cmp(b), Some(a.cmp(b)));
            println!("identity,{},{},{},{},{order},{},{first},{second},{},{}",
                a.index, a.generation, b.index, b.generation, (a == b) as u32,
                default.index, default.generation);
        }
    }
}

// A single page. Capture immediately before operations 3 and 4, or
// release an unedited capture on 5. Record actual rows lent to dense runs.
fn charges() {
    for rows in [64usize, 512] {
        let mut s = store(rows, rows as u32);
        let mut seed = 1183020;
        for i in 0..48 {
            let op = [0, 3, 1, 1, 1, 2, 2, 5, 1, 2, 4, 1, 0, 2, 1, 3][i % 16];
            let mut words = [0u64; 8];
            let row = [0, 0, 1, 63, 64, super::next(&mut seed) as usize][i % 6] % rows;
            let hold = (op >= 3).then(|| s.capture());
            match op {
                0 => s.reset_column_counters(),
                1 | 3 => s.require_mut::<Place>(s.at(row as u32).unwrap()).0 += 1,
                2 | 4 => s.query::<(&Speed, &mut Place)>().for_each_run(|first, (_, places)| {
                    for (j, p) in places.iter_mut().enumerate() {
                        let index = first as usize + j;
                        words[index / 64] |= 1 << (index % 64);
                        p.0 += 1;
                    }
                }),
                _ => (),
            }
            drop(hold);
            let st = s.column_stats().into_iter().find(|x| x.name == "Place").unwrap();
            let mut data = vec![rows as u64, op, row as u64];
            data.extend(words);
            data.extend([st.id, st.name.len() as u64, st.class as u64, st.row_bytes as u64,
                         st.page_rows as u64, st.live_rows as u64, st.allocated_pages as u64,
                         st.page_slots as u64, st.pages_copied, st.bytes_copied, st.rows_written,
                         st.copied_subpages_64]);
            emit("charges", &data);
        }
    }
}

// Public snapshot literals can contain any usize, even when no actual
// store would allocate that many rows. Compare checked overflow as well.
fn wide_stats() {
    let high = u32::MAX as usize + 1;
    let max = usize::MAX;
    for live in [0, 1, high - 1, high, high + 1, max] {
        for (pages, rows) in [
            (0, max), (1, max), (max, 1), (max, 2), (high, high),
            (high - 1, high + 1), (high - 1, high + 2),
            (high, 64), (high, 512), (2, high + 512),
            (max / 512, 512), (max / 512 + 1, 512),
            (max / 3, 3), (max / 3 + 1, 3), (max, max),
        ] {
            let st = ColumnStats {
                id: 1, name: "xy", class: Class::Saved, row_bytes: 13,
                page_rows: rows, live_rows: live, allocated_pages: pages, page_slots: pages,
                pages_copied: 1, bytes_copied: 9, rows_written: 2, copied_subpages_64: 3,
            };
            let occ = catch_unwind(|| st.occupancy()).map_or(u32::MAX, f32::to_bits);
            let projected = st.projected_64_row_bytes();
            emit("wide", &[live as u64, pages as u64, rows as u64, occ as u64,
                           projected.is_some() as u64, projected.unwrap_or_default()]);
        }
    }
    let origin = ColumnStats {
        id: 0, name: "A\0β", class: Class::Saved, row_bytes: 3,
        page_rows: 64, live_rows: 5, allocated_pages: 6, page_slots: 7,
        pages_copied: 8, bytes_copied: 9, rows_written: 10, copied_subpages_64: 11,
    };
    let fields = |s: &ColumnStats| [s.id, s.class as u64, s.row_bytes as u64, s.page_rows as u64,
        s.live_rows as u64, s.allocated_pages as u64, s.page_slots as u64,
        s.pages_copied, s.bytes_copied, s.rows_written, s.copied_subpages_64];
    for name in ["A\0β", "A\0γ", "A", "A\0β!", ""] {
        for i in 0..12 {
            let mut other = origin;
            other.name = name;
            match i {
                0 => other.id = 1,
                1 => other.class = Class::Derived,
                2 => other.row_bytes += high,
                3 => other.page_rows += high,
                4 => other.live_rows += high,
                5 => other.allocated_pages += high,
                6 => other.page_slots += high,
                7 => other.pages_copied += high as u64,
                8 => other.bytes_copied += high as u64,
                9 => other.rows_written += high as u64,
                10 => other.copied_subpages_64 += high as u64,
                _ => (),
            }
            let mut pair = fields(&origin).to_vec();
            pair.extend(fields(&other));
            for s in [origin.name, other.name] {
                let mut bytes = [0; 8];
                bytes[..s.len()].copy_from_slice(s.as_bytes());
                pair.extend([s.len() as u64, u64::from_le_bytes(bytes)]);
            }
            pair.push((origin == other) as u64);
            emit("equalstats", &pair);
        }
    }
}
