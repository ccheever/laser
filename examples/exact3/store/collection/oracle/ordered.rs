use crate::original::{
    decode_cut, order_key, primary_from_position, primary_key, PrimaryRecord, Summary,
};
use crate::{fixture, vector};
use exact_collection_api::{Collection, Cut, Identity, Position, Row, Value, Wire};
use sha2::{Digest, Sha256};
fn describe(c: &Collection<'_>) -> Vec<u8> {
    let v = spec(c);
    let mut bytes = vec![v.len() as u8];
    for word in v {
        bytes.extend(word.to_be_bytes());
    }
    bytes
}
pub fn cases() {
    use fixture::*;
    for marked in [false, true] {
        let c = if marked { &APART_SCHEMA } else { &SCHEMA }
            .collection(MESSAGES)
            .unwrap();
        for n in [0u32, 505, 506, 507, 508, 1025] {
            for trailer in ["", "a"] {
                let value = "\0".repeat(n as usize) + trailer;
                let key = primary_key(c, &[Value::Text(value)]).unwrap_or_default();
                vector(
                    "width",
                    &[&describe(c), &n.to_be_bytes(), &[trailer.len() as u8], &key],
                );
            }
        }
    }
    let mut mixed = vec![
        Value::Unsigned(u64::MAX),
        Value::Signed(-88),
        Value::Number(-0.5),
        Value::Boolean(true),
        Value::Text("a\0☑".into()),
        Value::Bytes(vec![255, 0, 7]),
    ];
    mixed.extend(mixed.clone());
    mixed.extend([Value::Null, Value::Null]);
    let mixed = Row {
        shape: 3,
        version: 2,
        fields: mixed,
    };
    for (schema, id, row) in [
        (&SCHEMA, MESSAGES, message("x\0a", 5.5)),
        (&APART_SCHEMA, MESSAGES, message("z", -5.0)),
        (&MIXED_SCHEMA, MESSAGES, mixed.clone()),
        (&MIXED_SCHEMA, OTHER_MESSAGES, mixed),
    ] {
        let c = schema.collection(id).unwrap();
        let position = c.position(&row).unwrap();
        let pk = primary_key(c, &position.key).unwrap();
        let ok = order_key(c, &position, 123).unwrap();
        let desc = describe(c);
        let mut loan = RecordLoan::default();
        loan.values(&position.order);
        loan.values(&position.key);
        let meta = loan
            .meta
            .iter()
            .flat_map(|w| w.to_be_bytes())
            .collect::<Vec<_>>();
        vector(
            "keys",
            &[
                &desc,
                &[
                    loan.meta.len() as u8,
                    loan.bytes.len() as u8,
                    pk.len() as u8,
                ],
                &meta,
                &loan.bytes,
                &pk,
                &ok,
            ],
        );
        let mut body = row.clone();
        let mut apart = Vec::new();
        let mut field = vec![];
        let marked = crate::original::marker(c).is_some();
        if marked {
            field = b"body".to_vec();
            apart.push(Summary {
                slot: 4,
                length: 4,
                hash: Sha256::digest(&field)[..16].try_into().unwrap(),
            });
            body.fields[4] = Value::Null;
        }
        let rec = PrimaryRecord {
            body,
            position: position.clone(),
            identity: Identity {
                collection: id,
                key: position.key.clone(),
            },
            generation: 11,
            stamp: 20,
            apart,
        };
        for mode in 0..6 {
            let mut r = rec.clone();
            let mut key = pk.clone();
            let mut blob = field.clone();
            match mode {
                1 => key[0] ^= 1,
                2 => r.body.shape += 1,
                3 => r.identity.collection += 1,
                4 => r.position.order.clear(),
                5 if marked => blob[0] = 0,
                _ => {}
            }
            let bytes = r.encode(crate::original::marker(c)).unwrap();
            let mut values = vec![Some(bytes.clone()), Some(blob.clone())].into_iter();
            let code = match crate::original::read_row(c, &key, &mut values) {
                Ok(Some(_)) => 0,
                Err(exact_collection_api::Refusal::SchemaChanged) => 9,
                Err(exact_collection_api::Refusal::DamagedStore) => 1,
                _ => panic!(),
            };
            vector(
                "checked",
                &[
                    &desc,
                    &[marked as u8, code, key.len() as u8, blob.len() as u8],
                    &key,
                    &blob,
                    &bytes,
                ],
            );
        }
        let pos = c.position_key(&position).unwrap();
        for n in (0..=pos.len()).step_by(4).chain([pos.len()]) {
            let bytes = &pos[..n];
            let result = primary_from_position(c, bytes).unwrap_or_default();
            vector("locator", &[&desc, &[n as u8], bytes, &result]);
        }
        let prefix = &position.order[..c.prefix_len];
        for cut in [
            Cut::Low,
            Cut::High,
            Cut::Before(position.clone()),
            Cut::After(position.clone()),
        ] {
            let bytes = c.cut_key(prefix, &cut).unwrap();
            for i in (0..bytes.len()).step_by(5).chain([bytes.len()]) {
                let mut data = bytes.clone();
                if i < data.len() {
                    data[i] ^= 255;
                }
                let mut decoded = vec![];
                let code = match decode_cut(c, prefix, &data) {
                    Err(_) => 0,
                    Ok(Cut::Low) => 1,
                    Ok(Cut::High) => 2,
                    Ok(value) => {
                        let mut pos = match &value {
                            Cut::Before(p) | Cut::After(p) => p.clone(),
                            _ => unreachable!(),
                        };
                        pos.order.drain(..prefix.len());
                        pos.write(&mut decoded).unwrap();
                        if matches!(value, Cut::Before(_)) {
                            3
                        } else {
                            4
                        }
                    }
                };
                vector(
                    "cut_read",
                    &[&desc, &[code, data.len() as u8], &data, &decoded],
                );
            }
        }
    }
}

pub fn wire_cases() {
    use crate::origin_fixture::*;
    for c in [&COLLECTION, &PROJECTED] {
        let position = c.position(&row("a\0z", "B")).unwrap();
        for tag in 0..5u8 {
            let mut values = RecordLoan::default();
            if tag != 0 && tag != 3 {
                values.values(&position.order);
                values.values(&position.key);
            }
            let mut body = vec![tag, values.meta.len() as u8, values.bytes.len() as u8];
            for n in values.meta {
                body.extend(n.to_be_bytes())
            }
            body.extend(values.bytes);
            let encoded = match tag {
                0 => c.cut_key(&[], &Cut::Low),
                1 => c.cut_key(&[], &Cut::Before(position.clone())),
                2 => c.cut_key(&[], &Cut::After(position.clone())),
                3 => c.cut_key(&[], &Cut::High),
                _ => c.position_key(&position),
            }
            .unwrap();
            vector("order_wire", &[&describe(c), &body, &encoded]);
        }
    }
}
