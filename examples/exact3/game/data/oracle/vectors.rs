// Each line is a family and the hex of a Rust Writer record. Rebuild
// from the pinned fixtures each time. No K code is linked into this binary.
#![allow(dead_code, unused_imports)]
use exact_game_data::*;
use std::cell::RefCell;
macro_rules! fixture {
    ($($name:ident),*)=>{$(mod $name { include!(concat!(env!("S"),"/",stringify!($name),".rs")); })*};
}
fixture!(
    slots,
    nested,
    ambiguous_shapes,
    hash,
    text,
    byte_list,
    skip,
    index,
    migration_work
);
fn emit(family: &str, w: Writer) {
    #[cfg(gds_fuzz)]
    fuzz::sink(family, w.as_bytes());
    #[cfg(not(gds_fuzz))]
    {
        use std::fmt::Write;
        let mut s = String::new();
        for b in w.as_bytes() {
            write!(&mut s, "{b:02x}").unwrap();
        }
        println!("{family} {s}");
    }
}
fn outcome(w: &mut Writer, err: Option<DecodeError>, pos: usize) {
    use DecodeError::*;
    let (code, at, why, id, tag) = match err {
        None => (0, 0, 0, 0, 0),
        Some(End { at }) => (1, at, 0, 0, 0),
        Some(Invalid { at, what }) => (
            2,
            at,
            match what {
                "a bool" => 1,
                "a length within the bytes" => 2,
                "a count within the bytes" => 3,
                "UTF-8" => 4,
                "the end of the value" => 5,
                "a shape" => 6,
                "a shape nested at most 64 deep" => 7,
                "unique field tags; give each field its own tag" => 8,
                "a byte read at most a thousand times" => 9,
                "a count the bytes that remain can hold" => 10,
                "a hole at a place the value has" => 11,
                "a growing list whose items encode to at least one byte" => 12,
                other => panic!("{other}"),
            },
            0,
            0,
        ),
        Some(UnknownField { ty, tag }) => (3, 0, 0, ty, tag),
        Some(MissingField { ty, tag }) => (4, 0, 0, ty, tag),
        Some(UnknownVariant { ty, tag }) => (5, 0, 0, ty, tag),
        Some(TooLong { capacity, len }) => (6, capacity, len as u32, 0, 0),
        Some(Reshaped { ty }) => (7, 0, 0, ty, 0),
    };
    w.u32(pos as u32);
    w.u32(code);
    w.u32(at as u32);
    w.u32(why);
    w.u64(id);
    w.u32(tag);
}
fn shape_bytes(shape: &Shape) -> Vec<u8> {
    let mut w = Writer::new();
    shape.encode(&mut w);
    w.into_bytes()
}
fn shape_case(bytes: &[u8]) {
    let mut reader = Reader::new(bytes);
    let v = Shape::decode(&mut reader);
    let mut w = Writer::new();
    w.bytes(bytes);
    outcome(&mut w, v.as_ref().err().cloned(), reader.position());
    if let Ok(shape) = v {
        w.u64(shape.least());
        w.bytes(&shape_bytes(&shape));
    }
    emit("schema", w)
}
fn skip_case(shape: Shape, bytes: &[u8], fault: CodecFault) {
    let mut reader = Reader::new(bytes);
    reader.set_fault(fault);
    let result = shape.skip(&mut reader);
    let mut w = Writer::new();
    w.bytes(&shape_bytes(&shape));
    w.bytes(bytes);
    w.u32(fault as u32);
    outcome(&mut w, result.err(), reader.position());
    w.u64(reader.steps());
    emit("skip", w);
}
// Defaults belong to the current declaration. Encode each as a
// length or u32::MAX followed by the writer's bytes in preorder.
fn defaults(w: &mut Writer, s: &Shape, d: Option<fn(&mut Writer)>) {
    if let Some(put) = d {
        w.section(put);
    } else {
        w.u32(u32::MAX);
    }
    match s {
        Shape::Option(x) | Shape::Seq(x, _) | Shape::Array(x, _) => defaults(w, x, None),
        Shape::Record(rec) => {
            for f in &rec.fields {
                defaults(w, &f.shape, f.default)
            }
        }
        Shape::Enum(en) => {
            for v in &en.variants {
                w.u32(u32::MAX);
                for f in &v.fields {
                    defaults(w, &f.shape, f.default)
                }
            }
        }
        _ => {}
    }
}
fn slot<O: Data, N: Data>(old: &O, fault: CodecFault, manual: bool) {
    let (a, b) = (O::shape(), N::shape());
    let mut wire = Wire::default();
    if manual {
        wire.record(record_id(&a), &[0, 1]);
    } else {
        a.evolved(&b, 0, &mut wire).unwrap();
    }
    let mut input = Writer::new();
    old.encode(&mut input);
    let nested = matches!(&a,Shape::Record(rec) if rec.fields.len()==1);
    input.u32(if nested { 0xfeed } else { 0xfeedf00d });
    let mut r = Reader::evolving(input.as_bytes(), &wire);
    r.set_fault(fault);
    nested::READS.with(|n| n.set(0));
    let decoded = N::decode(&mut r);
    let reads = nested::READS.with(|n| n.get());
    let mut w = Writer::new();
    w.bytes(&shape_bytes(&a));
    w.bytes(&shape_bytes(&b));
    w.bytes(input.as_bytes());
    w.u32(fault as u32);
    w.u32(reads as u32);
    w.bool(manual);
    w.section(|w| defaults(w, &b, None));
    let mut pairs = Vec::new();
    extras::retired_pairs(&b, &mut pairs, &mut 0);
    w.u32(pairs.len() as u32);
    for (node, tag) in pairs {
        w.u32((node / 8) as u32);
        w.u32(tag);
    }
    outcome(&mut w, decoded.as_ref().err().cloned(), r.position());
    w.bytes(&decoded.map(|v| encode(&v)).unwrap_or_default());
    let tail = r.u32();
    outcome(&mut w, tail.clone().err(), r.position());
    w.u32(tail.unwrap_or_default());
    emit("slot", w);
}
fn loose_vector(fault: CodecFault, result: Result<(u32, u32), DecodeError>, pos: usize) {
    let mut w = Writer::new();
    w.u32(fault as u32);
    w.u64(fnv1a(b"loose"));
    w.raw(&[8, 0, 0, 0, 3, 0, 0, 0]);
    outcome(&mut w, result.clone().err(), pos);
    if let Ok((x, y)) = result {
        w.u32(x);
        w.u32(y);
    }
    emit("loose", w);
}
thread_local! {static OPS:RefCell<Vec<(u32,u32)>>=RefCell::default();}
fn index_row(op: u32, k: u32) {
    OPS.with(|v| v.borrow_mut().push((op, k)));
}
fn index_cases() {
    index::capture();
    let mut seed = 0x35678009u32;
    for n in [0, 1, 2, 3, 5, 7, 13, 16, 17, 31, 63, 64] {
        let before = (0..n)
            .map(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                ((seed % 9) as i32 - 4, char::from(32 + i))
            })
            .collect::<Vec<_>>();
        for fault in [SortFault::None, SortFault::ReverseEqual] {
            let mut after = before.clone();
            let mut scratch = SortScratch::new();
            scratch.set_fault(fault);
            shared_sort_by_key_with(&mut after, &mut scratch, |p| p.0.pack());
            sort_row(&before, &after, fault == SortFault::ReverseEqual);
        }
    }
    let mut m = KeyMap::<u32, u64>::new();
    m.set_limit(8);
    let mut w = Writer::new();
    OPS.with(|ops| {
        for &(op, k) in ops.borrow().iter() {
            let n = m.len();
            let refused = op == 0 && n == 8 && !m.contains_key(k);
            let moves = m.moves();
            let old = if refused {
                assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                    || m.insert(k, k as u64 + 1)
                ))
                .is_err());
                assert_eq!(moves, m.moves());
                None
            } else if op == 0 {
                m.insert(k, k as u64 + 1)
            } else {
                m.remove(k)
            };
            w.u32(op);
            w.u32(k);
            w.u32(if refused { 12 } else { 0 });
            w.u64(old.unwrap_or(u64::MAX));
            w.len(m.len());
            for (k, &v) in m.iter() {
                w.u32(k);
                w.u64(v);
            }
        }
    });
    emit("tree", w);
}
fn join(parts: &[&str]) {
    let mut w = Writer::new();
    w.len(parts.len());
    for part in parts {
        w.str(part);
    }
    w.str(&exact_game_data::text(parts));
    emit("join", w);
}
fn main() {
    #[cfg(gds_fuzz)]
    {
        fuzz::run();
        return;
    }
    #[allow(unreachable_code)]
    text::capture();
    let bytes = hash::noise(40);
    for before in 0..=8 {
        let mut h = Hasher::new();
        h.raw(&bytes[..before]);
        h.u64(0x0102_0304_0506_0708);
        h.bytes(&bytes[before..]);
        h.str("a name");
        let mut w = Writer::new();
        w.len(before);
        w.bytes(&bytes);
        w.u64(h.finish());
        emit("stream", w);
    }

    extras::cases();
    extras::containers();
    extras::chunks();
    extras::messages();
    extras::evolution();
    extras::generated_evolution();
    extras::sip_words();
    extras::lists();
    extras::boundaries();
    extras::plans();
    extras::migrations();
    extras::views();
    extras::debug_cases();
    extras::diagnostics();
    extras::conversions();
    shared::equality();
    shared::values();
    shared::fragments();
    shared::decode_errors();
    shared::sorts();
    shared::fields();
    shared::evolves();
    shared::declares();
    shared::slot_cases();
    shared::handles();
    // The limit probes deliberately catch a panic. Other panics still fail the command.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    index_cases();
    std::panic::set_hook(hook);
    for n in text::numbers() {
        let mut w = Writer::new();
        w.u64(n);
        w.str(&decimal(n));
        w.str(&signed(n as i64));
        w.str(&signed((n as i64).wrapping_neg()));
        w.raw(hex16(n).as_bytes());
        emit("digits", w)
    }
    for (a, b, c) in text::CASES {
        for n in [0, 1, 2, 3, 9, usize::MAX] {
            let mut w = Writer::new();
            w.str(a);
            w.str(b);
            w.str(c);
            w.u64(n as u64);
            w.u32(find(a, b).map_or(u32::MAX, |v| v as u32));
            w.str(&replacen(a, b, c, n));
            emit("search", w);
        }
    }
    let noise = hash::noise(600);
    for n in 0..300 {
        let lo = 0x9e3779b97f4a7c15u64.wrapping_mul(n as u64);
        let hi = !(n as u64) << 17;
        let bytes = &noise[n..2 * n];
        let mut sip = Sip::<2, 4>::keyed(lo, hi);
        sip.raw(bytes);
        let mut w = Writer::new();
        w.u64(lo);
        w.u64(hi);
        w.bytes(bytes);
        w.u64(sip.finish());
        w.u64(fnv1a(bytes));
        w.u64(variant_id(lo, hi as u32));
        emit("sip", w);
    }
    use byte_list::list;
    for bytes in [
        vec![],
        vec![1, 0],
        list(0, 0),
        list(3, 3),
        list(3, 2),
        list(3, 4),
        list(255, 255),
        list(u32::MAX, 5),
    ] {
        let mut r = Reader::new(&bytes);
        let v = Vec::<u8>::decode(&mut r).and_then(|v| r.finish().map(|_| v));
        let mut w = Writer::new();
        w.bytes(&bytes);
        outcome(&mut w, v.as_ref().err().cloned(), r.position());
        w.bytes(&v.unwrap_or_default());
        emit("list", w);
    }
    use ambiguous_shapes::duplicate;
    for shape in [
        duplicate(),
        Shape::Option(Box::new(duplicate())),
        Shape::Seq(Box::new(duplicate()), Cap::NONE),
    ] {
        shape_case(&shape_bytes(&shape));
    }
    let mut seed = 0xc3e65d617a39b4d7u64;
    for i in 0..256 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut bytes = seed.to_le_bytes().to_vec();
        bytes[0] %= 20;
        shape_case(&bytes[..i % 9]);
        let mut w = Writer::new();
        w.u64(seed);
        w.bool(std::str::from_utf8(&seed.to_le_bytes()).is_ok());
        let mut values = Writer::new();
        values.f32(f32::from_bits(seed as u32));
        values.f64(f64::from_bits(seed));
        w.raw(values.as_bytes());
        emit("fields", w);
    }
    for d in [0, 1, 63, 64, 65] {
        let mut b = vec![14; d];
        b.push(0);
        shape_case(&b);
    }
    for n in [128u32, 1024, u32::MAX] {
        for fault in [CodecFault::None, CodecFault::CountUnbounded] {
            if fault == CodecFault::CountUnbounded && n == u32::MAX {
                continue;
            }
            let a = Seq::<(), 4>::shape();
            skip_case(a, &n.to_le_bytes(), fault);
            let data = n.to_le_bytes();
            let mut r = Reader::new(&data);
            let err = Seq::<(), 4>::decode(&mut r).err();
            let mut w = Writer::new();
            w.u32(n);
            outcome(&mut w, err, r.position());
            emit("cap", w);
        }
        if n != u32::MAX {
            skip_case(
                Seq::<u8, 4>::shape(),
                &[n.to_le_bytes().as_slice(), &[0; 8]].concat(),
                CodecFault::None,
            );
        }
    }
    for f in [
        CodecFault::None,
        CodecFault::NoFinish,
        CodecFault::SavedOrder,
    ] {
        let _ = slots::accept(f);
    }
    slots::extra();
    nested::capture();
    for n in [256, 2048] {
        let fields: Vec<_> = (0..n)
            .map(|tag| Field {
                tag,
                name: "",
                shape: Shape::U8,
                default: None,
            })
            .collect();
        for scan in [false, true] {
            let mut report = LoadReport::default();
            let work = if scan {
                fields
                    .iter()
                    .map(|f| report.field_counted(1, f.tag, false, false, true))
                    .sum()
            } else {
                report.removed_fields(1, &fields)
            };
            let mut w = Writer::new();
            w.u32(n);
            w.u32(scan as u32);
            w.u64(work);
            w.len(report.fields.len());
            for f in report.fields {
                w.u32(f.tag);
                w.u64(f.removed);
                w.u64(f.changed);
            }
            emit("work", w)
        }
    }
}
mod extras;
#[cfg(gds_fuzz)]
mod fuzz;
mod shared;

fn sort_row(before: &[(i32, char)], after: &[(i32, char)], rev: bool) {
    let mut w = Writer::new();
    w.bool(rev);
    w.u32(before.len() as u32);
    for &(key, letter) in before {
        w.u64(key.pack());
        w.u32(letter as u32);
    }
    for &(key, letter) in after {
        w.u64(key.pack());
        w.u32(letter as u32);
    }
    emit("sort", w)
}
