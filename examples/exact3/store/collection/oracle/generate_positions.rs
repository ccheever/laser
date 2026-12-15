pub fn generate(r: &mut crate::Stream, i: usize) {
    use fixture::*;
    let (c, row) = if i % 2 == 0 {
        (
            SCHEMA.collection(MESSAGES).unwrap(),
            message(&r.word(), (r.next() as i64) as f64),
        )
    } else {
        let mut fields = vec![
            Value::Unsigned(r.next()),
            Value::Signed(r.next() as i64),
            Value::Number(-0.5),
            Value::Boolean(i % 4 == 1),
            Value::Text(r.word()),
            Value::Bytes(vec![i as u8, 0, 7]),
        ];
        fields.extend(fields.clone());
        fields.extend([Value::Null, Value::Null]);
        let id = if r.pick(2) == 0 {
            MESSAGES
        } else {
            OTHER_MESSAGES
        };
        (
            MIXED_SCHEMA.collection(id).unwrap(),
            Row {
                shape: 3,
                version: 2,
                fields,
            },
        )
    };
    let desc = describe(c);
    let position = c.position(&row).unwrap();
    let mut b = c.position_key(&position).unwrap();
    r.alter(&mut b, i);
    let result = primary_from_position(c, &b).unwrap_or_default();
    vector(
        "locator",
        &[&desc, &[b.len().try_into().unwrap()], &b, &result],
    );
    let prefix = &position.order[..c.prefix_len];
    let cut = match r.pick(12) {
        0 => Cut::Low,
        1 => Cut::High,
        2..=6 => Cut::After(position.clone()),
        _ => Cut::Before(position.clone()),
    };
    let mut data = c.cut_key(prefix, &cut).unwrap();
    r.alter(&mut data, i);
    // Cut components are ordered bits. Infinities and NaNs can be
    // decoded here even though the ordinary Wire writer refuses them.
    let mut heap = vec![0; 64 + spec(c).len() * 6 + data.len()];
    let mut plain = vec![0; data.len()];
    let got = crate::k::col_position_parts(&spec(c), &data, false, &mut heap, &mut plain);
    let expected = match decode_cut(c, prefix, &data) {
        Err(_) => 0,
        Ok(Cut::Low) => 1,
        Ok(Cut::High) => 2,
        Ok(value) => {
            let pos = match &value {
                Cut::Before(p) | Cut::After(p) => p,
                _ => unreachable!(),
            };
            for (index, values) in [(5, &pos.order[prefix.len()..]), (6, &pos.key[..])] {
                let at = heap[index] as usize;
                assert_eq!(heap[at] as usize, values.len(), "cut {desc:?} {data:?}");
                for (j, v) in values.iter().enumerate() {
                    let p = heap[at + 1 + j] as usize;
                    let x = heap[p + 1];
                    let bytes = || {
                        let q = x as usize;
                        (0..heap[q] as usize)
                            .map(|i| (heap[q + 1 + i / 8] >> (8 * (i % 8))) as u8)
                            .collect::<Vec<_>>()
                    };
                    let same = match (heap[p], v) {
                        (1, Value::Unsigned(n)) => x == *n,
                        (2, Value::Signed(n)) => x as i64 == *n,
                        (3, Value::Number(n)) => {
                            x == n.to_bits() || (n.is_nan() && f64::from_bits(x).is_nan())
                        }
                        (4, Value::Boolean(b)) => x == u64::from(*b),
                        (5, Value::Text(s)) => bytes() == s.as_bytes(),
                        (6, Value::Bytes(b)) => bytes() == *b,
                        _ => false,
                    };
                    assert!(same, "cut {desc:?} {data:?} {v:?} != {:?} {x}", heap[p]);
                }
            }
            if matches!(value, Cut::Before(_)) {
                3
            } else {
                4
            }
        }
    };
    assert_eq!(got, Ok(expected), "cut {desc:?} {data:?}");
}
