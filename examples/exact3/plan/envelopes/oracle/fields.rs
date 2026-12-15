// The pinned generator's private read_fields and write_fields implementations
// are included in this driver alongside the original type declarations.
use exact_plan::bytes::{Reader, Writer};
use exact_plan::{ActionsId, Code, FetchesId, FieldsId, PlanError, RegionsId, SlotsId, TypesId};
use std::io::Write;
include!("declarations.rs");
include!("account_collection.rs");
include!("paged_collection.rs");
include!("collection.rs");

fn roundtrip(op: u8, r: &mut Reader<'_>) -> Result<Vec<u8>, PlanError> {
    let mut dst = Writer::default();
    match op {
        0 => AccountPartition::read_fields(r)?.write_fields(&mut dst),
        1 => Paging::read_fields(r)?.write_fields(&mut dst),
        2 => OriginOrder::read_fields(r)?.write_fields(&mut dst),
        3 => WriteSite::read_fields(r)?.write_fields(&mut dst),
        4 => ServedPart::read_fields::<false>(r, false)?.write_fields(&mut dst, false),
        5 => ServedPart::read_fields::<true>(r, true)?.write_fields(&mut dst, true),
        6 => Declaration::read_fields(r, "notes", None)?.write_fields(&mut dst),
        _ => unreachable!(),
    }
    Ok(dst.into_vec())
}

fn record(output: &mut Vec<u8>, op: u8, data: &[u8]) {
    output.push(op);
    output.extend((data.len() as u32).to_le_bytes());
    output.extend(data);
    let mut r = Reader::new(data);
    let result = roundtrip(op, &mut r);
    output.extend((r.position() as u32).to_le_bytes());
    let (tag, x, y) = match result {
        Ok(bytes) => {
            assert_eq!(bytes, &data[..r.position()]);
            (0, 0, 0)
        }
        Err(PlanError::Truncated { needed, available }) => (1, needed as u32, available as u32),
        Err(PlanError::BadCount(n)) => (10, n, 0),
        Err(PlanError::BadUtf8) => (11, 0, 0),
        Err(PlanError::UnknownEnum { value, .. }) => (13, value.into(), 0),
        Err(e) => panic!("{e:?}"),
    };
    output.push(tag);
    output.extend(x.to_le_bytes());
    output.extend(y.to_le_bytes());
}

fn main() {
    let mut out = Vec::new();
    let mut count = 0;
    let mut seed = 0x9ea78fffu32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for k in 0..16 {
        for op in 0..7 {
            let mut w = Writer::default();
            let site = || WriteSite {
                action: ActionsId(5),
                statement_offset: 12,
                operation: match k % 4 {
                    0 => Operation::Add,
                    1 => Operation::Remove,
                    2 => Operation::Put,
                    _ => Operation::Set,
                },
                argument: Code {
                    offset: 0x12,
                    len: 257,
                },
                result: (k % 2 == 0).then_some(SlotsId(99)),
                pending: None,
            };
            match op {
                0 => AccountPartition {
                    policy: next() as u8,
                }
                .write_fields(&mut w),
                1 => Paging {
                    next_kind: k % 2,
                    cursor_pointer: "/résult/次".into(),
                    query_param: "page".into(),
                    max_pages: next() as u16,
                }
                .write_fields(&mut w),
                2 => OriginOrder {
                    field: FieldsId(next()),
                    descending: k % 2 == 0,
                }
                .write_fields(&mut w),
                3 => site().write_fields(&mut w),
                4 | 5 => ServedPart {
                    source: FetchesId(next()),
                    second_key: (k % 2 == 1).then_some(FieldsId(next())),
                    field_pointers: vec!["".into(), "/body/0".into()],
                }
                .write_fields(&mut w, op == 5),
                _ => Declaration {
                    name: "notes".into(),
                    shape: TypesId(next()),
                    key: FieldsId(next()),
                    authority: 0,
                    order: vec![0, 255, 1],
                    region: RegionsId(next()),
                    pitch: f64::from_bits(((next() as u64) << 32) | next() as u64),
                    pending: SlotsId(0),
                    current: SlotsId(1),
                    failure: SlotsId(2),
                    sites: vec![site(), site()],
                    entities: vec!["".into(), "é📬".into()],
                    served: None,
                }
                .write_fields(&mut w),
            }
            let mut data = w.into_vec();
            if k == 0 {
                for end in 0..data.len() {
                    record(&mut out, op, &data[..end]);
                    count += 1;
                }
            }
            data.extend([18, 52]);
            record(&mut out, op, &data);
            count += 1;
            let at = next() as usize % data.len();
            data[at] = 255;
            record(&mut out, op, &data);
            count += 1;
        }
    }
    for (op, data) in [
        (2, vec![0, 0, 0, 0, 2]),
        (3, vec![255; 25]),
        (1, vec![0, 1, 0, 0, 0, 255]),
        (5, vec![1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]),
    ] {
        record(&mut out, op, &data);
        count += 1;
    }
    std::fs::File::create("fields.bin")
        .unwrap()
        .write_all(&out)
        .unwrap();
    println!("{count} field vectors");
}
