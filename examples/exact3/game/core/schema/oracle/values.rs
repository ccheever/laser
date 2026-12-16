use exact_game_core::{
    data::{self, Data, DecodeError, Shape},
    Registration,
};
use std::io::Write;
include!(concat!(env!("SCHEMA_DIR"), "/oracle/adapter/shapes.rs"));

fn record(line: String) {
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open("values.txt")
        .unwrap();
    writeln!(f, "{line}").unwrap();
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn error(e: &DecodeError) -> String {
    use DecodeError::*;
    match e {
        End { at } => format!("1 {at} 0 0 0"),
        Invalid { at, what } => format!(
            "2 {at} {} 0 0",
            match *what {
                "a bool" => 1,
                "a length within the bytes" => 2,
                "a count within the bytes" => 3,
                "table row count exceeds remaining input bytes" => 9,
                "UTF-8" => 4,
                "the end of the value" => 5,
                "a growing list whose items encode to at least one byte" => 6,
                "no row" => 7,
                _ => panic!("{what}"),
            }
        ),
        UnknownVariant { ty, tag } => format!("5 0 0 {ty} {tag}"),
        TooLong { capacity, len } => format!("6 0 0 {capacity} {len}"),
        _ => panic!("{e}"),
    }
}

fn emit(
    shape: Shape,
    src: &[u8],
    count: u32,
    store: bool,
    payload: u64,
    result: Result<Vec<u8>, &DecodeError>,
) {
    let mut w = data::Writer::new();
    shape.encode(&mut w);
    let mut caps = vec![];
    // The pinned row vectors predate the graph and only transport capacities.
    shape_marks(&shape, &mut caps, false);
    let caps = caps
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let answer = match result {
        Ok(v) => format!("0 0 0 0 0 {}", hex(&v)),
        Err(e) => format!("{} -", error(e)),
    };
    record(format!(
        "rows {} {caps} {count} {} {store} {payload} {answer}",
        hex(w.as_bytes()),
        hex(src)
    ));
}

fn observe<T: Data>(src: &[u8]) -> Result<T, DecodeError> {
    let value = data::decode::<T>(src);
    let shape = if std::any::type_name::<T>() == std::any::type_name::<Vec<()>>() {
        // Vec::shape asserts at declaration time for zero-width items.
        Shape::Seq(Box::new(<()>::shape()), data::Cap::NONE)
    } else {
        T::shape()
    };
    emit(shape, src, 1, false, 0, value.as_ref().map(data::encode));
    value
}

fn rows(reg: &Registration, id: u64, n: u32, bytes: &[u8]) {
    let mut w = data::Writer::new();
    let result = reg.read_rows(id, n, bytes, &mut w).unwrap();
    if let Ok(read) = result {
        assert_eq!(read, bytes.len());
    } else {
        assert!(w.as_bytes().is_empty());
    }
    emit(
        reg.saved_column(id).unwrap().1,
        bytes,
        n,
        true,
        (reg.saved_column(id).unwrap().0.kind)(64).page_bytes(),
        result.as_ref().map(|_| w.as_bytes().to_vec()),
    );
}

#[test]
fn more_values() {
    for bits in [0x80000000u32, 0, 0x7fc00001, 0xffa00000, 0x7f800000] {
        let _ = observe::<f32>(&bits.to_le_bytes());
    }
    for bits in [
        0x7ff0000000000001u64,
        0xfff0000000000000,
        0x8000000000000000,
    ] {
        let _ = observe::<f64>(&bits.to_le_bytes());
    }
    let _ = observe::<String>(&[1, 0, 0, 0, 0xff]);
    let _ = observe::<String>(&[2, 0, 0, 0, 1]);
    let _ = observe::<data::Seq<(), 4>>(&u32::MAX.to_le_bytes());
    let _ = observe::<Vec<()>>(&[1, 0, 0, 0, 0]);
    let _ = observe::<derive_names::Gesture>(&data::encode(&derive_names::Gesture::Still)).unwrap();
}

mod declarations;
mod derive_names;
mod values;

include!(concat!(env!("SCHEMA_DIR"), "/oracle/paths.rs"));

#[test]
fn wire_messages() {
    use exact_game_core::SimError::*;
    let name = "État 🥕";
    let other = "other";
    let big = u64::MAX;
    let why = "is not registered";
    let field = "paused";
    for (code, a, b, x, y, error) in [
        (3, name, "", 0, 0, DuplicateList { name }),
        (4, name, other, 0, 0, DuplicateId { name, other }),
        (5, name, "", 0, 0, DerivedReadsNothing { name }),
        (6, name, "", 15, 0, DerivedReadsUnknown { name, id: 15 }),
        (
            7,
            name,
            "",
            0,
            170,
            DuplicateCapability {
                name,
                first: 0,
                second: 170,
            },
        ),
        (8, "", why, big, 0, Content { id: big, why }),
        (14, "", "invalid", 0, 0, Shape { what: "invalid" }),
        (15, field, why, 0, 0, Pause { field, why }),
    ] {
        record(format!(
            "message {code} {} {} {x} {y} {}",
            hex(a.as_bytes()),
            hex(b.as_bytes()),
            hex(error.to_string().as_bytes())
        ));
    }
}

#[test]
fn zero_width() {
    use data::{Cap, Record};
    let huge = u32::MAX.to_le_bytes();
    let empty = Shape::Record(Record {
        id: 1,
        name: "",
        fields: vec![],
        retired: data::Retired::default(),
    });
    for (shape, bytes) in [
        (Shape::Seq(Box::new(empty.clone()), Cap::NONE), &huge[..]),
        (Shape::Array(Box::new(empty), u32::MAX), &[][..]),
    ] {
        let mut header = data::Writer::new();
        shape.encode(&mut header);
        let mut r = data::Reader::new(bytes);
        let skip = shape.skip(&mut r).is_ok();
        let show = shape
            .render(&mut data::Reader::new(bytes), &mut String::new())
            .is_ok();
        let diff = shape
            .first_difference(
                &mut data::Reader::new(bytes),
                &mut data::Reader::new(bytes),
                &mut Vec::new(),
            )
            .is_ok();
        record(format!(
            "empty {} {} {skip} {} {show} {diff}",
            hex(header.as_bytes()),
            hex(bytes),
            r.position()
        ));
    }
}

#[test]
fn zz_authoring() {
    declarations::authors();
}

// Boundary witnesses for the fixed-capacity codecs. Keep the four-byte
// maximum Unicode scalar intact when crossing the text limit.
#[test]
fn zero_and_exact_capacity() {
    for s in ["", "a"] {
        let _ = observe::<data::Str<0>>(&data::encode(&s.to_owned()));
    }
    for s in ["abc", "\u{10ffff}", "\u{10ffff}a"] {
        let _ = observe::<data::Str<4>>(&data::encode(&s.to_owned()));
    }
    for count in 1u32..=3 {
        let _ = observe::<data::Seq<(), 2>>(&count.to_le_bytes());
        let mut bytes = count.to_le_bytes().to_vec();
        bytes.extend(0..count as u8);
        let _ = observe::<data::Seq<u8, 2>>(&bytes);
    }
}
