pub fn generate(r: &mut crate::Stream, i: usize) {
    let c = fixture::SCHEMA.collection(fixture::MESSAGES).unwrap();
    let mut body = fixture::message(&r.word(), (r.next() as i64) as f64);
    let position = c.position(&body).unwrap();
    let identity = Identity {
        collection: c.id,
        key: position.key.clone(),
    };
    let mut apart = vec![];
    if r.pick(2) == 0 {
        body.fields[4] = Value::Null;
        apart.push(Summary {
            slot: 4,
            length: r.next() as _,
            hash: [i as u8; 16],
        });
    } else {
        body.fields.extend([
            Value::Null,
            Value::Boolean(i % 2 == 0),
            Value::Signed(r.next() as i64),
            Value::Bytes(r.next().to_le_bytes().to_vec()),
            Value::Text(r.word()),
            Value::Number(-0.0),
        ]);
    }
    let v = PrimaryRecord {
        body,
        identity,
        position,
        generation: r.next(),
        stamp: r.next(),
        apart,
    };
    let mut b = v.encode(APART.as_ref()).unwrap();
    r.alter(&mut b, i);
    if !b.is_empty() && r.pick(10) == 0 {
        b[0] = i as u8
    }
    check(r.pick(4) != 0, &b);
}
