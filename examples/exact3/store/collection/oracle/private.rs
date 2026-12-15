fn inspect(name: &str, bytes: &[u8]) {
    let mut fields = vec![];
    match name {
        "cover" => {
            let code = Cover::decode(bytes).map_or(0, |v| 1 + v.loaded as u8);
            fields.push(code);
            fields.push(u8::from(number(bytes).is_ok()));
            fields.push(u8::from(split_version(bytes).is_ok()));
        }
        "origin" => fields.push(match decode_head(Some(bytes)) {
            Err(_) => 0,
            Ok(v) => 1 + u8::from(v.last_op.is_some()),
        }),
        "shape" => fields.extend([false, true].map(|p| u8::from(shape_reads_whole(bytes, p)))),
        "paged" => fields.push(match paged_head(bytes) {
            Err(_) => 0,
            Ok(None) => 1,
            Ok(Some(_)) => 2,
        }),
        _ => unreachable!(),
    }
    vector(name, &[&fields, bytes])
}

pub fn harvest() {
    writes();
    for generation in [0, 1, u32::MAX as u64, u64::MAX] {
        for loaded in [false, true] {
            let bytes = Cover { generation, loaded }.encode();
            for n in [0, 1, 7, 8, 9] {
                inspect("cover", &bytes[..n]);
            }
            let mut bad = bytes;
            bad[0] = 2;
            inspect("cover", &bad);
        }
        for last_op in [
            None,
            Some(OperationId {
                epoch: 0x10203040,
                counter: u64::MAX,
            }),
        ] {
            let bytes = encode_head(OriginHead {
                seq: generation,
                last_op,
            });
            inspect("origin", &bytes);
            inspect("origin", &bytes[..bytes.len() - 1]);
            let mut longer = bytes;
            longer.push(0);
            inspect("origin", &longer);
        }
    }
    for n in 0..=28 {
        let mut bytes = vec![0u8; 28];
        bytes[16] = 1;
        inspect("shape", &bytes[..n]);
        if n < 28 {
            bytes[n] = 255;
            inspect("shape", &bytes);
        }
    }
    let mut paged = 1u64.to_be_bytes().to_vec();
    paged.push(2);
    for part in [super::reload::APP, super::reload::NAME] {
        part.to_string().write(&mut paged).unwrap();
    }
    paged.extend([9; 32]);
    for i in 0..=paged.len() {
        inspect("paged", &paged[..i]);
        if i < paged.len() {
            let mut bad = paged.clone();
            bad[i] ^= 255;
            inspect("paged", &bad);
        }
    }
    paged.push(0);
    inspect("paged", &paged);
    for (l, r, center) in [
        (0, 0, 0),
        (1, 1, BYTE_CAP - 4),
        (2, 2, BYTE_CAP),
        (127, 128, 1),
        (128, 128, 1),
        (4, 4, BYTE_CAP - 84),
        (3, 5, BYTE_CAP - 24),
        (254, 2, BYTE_CAP),
    ] {
        for forward in [true, false] {
            for (x, y) in [(3, 2), (0, 0)] {
                let sizes = [vec![10; l + x], vec![10; r + y]];
                let mut result = vec![l as u8, r as u8, forward as u8];
                result.extend((center as u32).to_be_bytes());
                let (a, b, actual, limit) = match trim([l, r], &sizes, center, forward) {
                    Ok([a, b]) => (a as u32, b as u32, 0, 0),
                    Err(Refusal::OversizeDemand(d)) => {
                        (d.before, d.after, d.size.actual, d.size.limit)
                    }
                    _ => unreachable!(),
                };
                for v in [a, b, actual as u32, limit as u32] {
                    result.extend(v.to_be_bytes());
                }
                result.extend([x as u8, y as u8]);
                vector("trim", &[&result]);
            }
        }
    }
}

fn writes() {
    let mut w = Writes::new(Some(64));
    let mut x = 0x2acdu32;
    for i in 0..96 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = if i == 10 {
            vec![]
        } else {
            vec![1, (x % 7) as u8]
        };
        let value = vec![(x >> 8) as u8; (x % 19) as usize];
        let op = if i < 10 { 0 } else { 1 + ((x >> 16) % 5) as u8 };
        let result = match op {
            0 => w.visit(),
            1 => w.put(key.clone(), value.clone()),
            2 => w.delete(key.clone()),
            3 => w.mark(key.clone(), Some(value.clone())),
            4 => w.mark(key.clone(), None),
            _ => {
                w.forget_mark(&key);
                Ok(())
            }
        };
        let (code, actual) = match result {
            Ok(()) => (0, 0),
            Err(Refusal::WrongKey) => (1, 0),
            Err(Refusal::OversizeBatch(size)) => (2, size.actual),
            _ => unreachable!(),
        };
        let mut trace = vec![
            op,
            code,
            key.len() as u8,
            value.len() as u8,
            w.entries.len() as u8,
            w.probe.as_ref().unwrap().remaining as u8,
        ];
        for v in [w.packet, w.submitted, actual as usize] {
            trace.extend((v as u32).to_be_bytes());
        }
        trace.extend(key);
        trace.extend(value);
        for (key, v) in w.entries.iter() {
            trace.extend(key);
            if let Some(v) = v {
                trace.push(v.len() as u8);
                trace.extend(v);
            } else {
                trace.push(255);
            }
        }
        vector("write", &[&trace]);
    }
}
