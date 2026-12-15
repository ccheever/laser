use super::{fixture, vector};
use exact_collection::storage::{PrimaryRecord, Summary};
use exact_collection_api::{Identity, Row, Value, Wire, APART};
fn check(mark: bool, bytes: &[u8]) {
    let mut echo = vec![];
    let code = match PrimaryRecord::decode(bytes, if mark { APART.as_ref() } else { None }) {
        Ok(record) => {
            echo = record.encode(APART.as_ref()).unwrap();
            0
        }
        Err(e) => e as u8 + 1,
    };
    vector(
        "decode",
        &[
            &[mark as u8, code],
            &(bytes.len() as u32).to_be_bytes(),
            bytes,
            &echo,
        ],
    );
}
pub fn cases() {
    let c = fixture::SCHEMA.collection(fixture::MESSAGES).unwrap();
    let row = fixture::message("room\0ß", 4.25);
    let position = c.position(&row).unwrap();
    let identity = Identity {
        collection: c.id,
        key: position.key.clone(),
    };
    let mut record = PrimaryRecord {
        body: row.clone(),
        identity,
        position,
        generation: u64::MAX,
        stamp: 123,
        apart: vec![],
    };
    for kind in 0..5 {
        record.body = row.clone();
        record.apart.clear();
        match kind {
            1 => record.body.fields.extend([
                Value::Unsigned(u64::MAX),
                Value::Signed(i64::MIN),
                Value::Boolean(true),
                Value::Number(-0.0),
                Value::Null,
                Value::Bytes(vec![255, 0, 1]),
            ]),
            2 => {
                record.body.fields[4] = Value::Null;
                record.apart.push(Summary {
                    slot: 4,
                    length: 888,
                    hash: [7; 16],
                });
            }
            3 => record.body.fields.push(Value::Number(f64::INFINITY)),
            4 => record.apart.push(Summary {
                slot: 22,
                length: 8,
                hash: [0; 16],
            }),
            _ => {}
        }
        for (only, mark) in [(true, false), (false, false), (false, true)] {
            let loan = if only {
                RecordLoan::row(&record.body)
            } else {
                RecordLoan::primary(&record)
            };
            let mut bytes = vec![];
            let status = if only {
                record.body.write(&mut bytes)
            } else {
                record
                    .encode(if mark { APART.as_ref() } else { None })
                    .map(|v| bytes = v)
            };
            let code = status.err().map_or(0, |e| e as u8 + 1);
            if code != 0 {
                bytes.clear();
            }
            let meta = loan
                .meta
                .iter()
                .flat_map(|w| w.to_be_bytes())
                .collect::<Vec<_>>();
            vector(
                "primary",
                &[
                    &[
                        only as u8,
                        mark as u8,
                        code,
                        loan.meta.len() as u8,
                        loan.bytes.len() as u8,
                    ],
                    &meta,
                    &loan.bytes,
                    &bytes,
                ],
            );
            if !only && mark && code == 0 {
                check(!mark, &bytes);
                check(mark, &bytes);
                for i in (0..bytes.len()).step_by(7) {
                    check(mark, &bytes[..i]);
                    let mut bad = bytes.clone();
                    bad[i] ^= 255;
                    check(mark, &bad);
                }
                bytes.push(0);
                check(mark, &bytes);
            }
        }
    }
}
