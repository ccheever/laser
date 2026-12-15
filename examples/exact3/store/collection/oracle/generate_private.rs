pub fn generate(r: &mut crate::Stream, i: usize) {
    let x = r.next();
    let mut b = x.to_be_bytes().to_vec();
    if r.pick(3) == 0 {
        b.insert(0, r.pick(2) as u8)
    }
    if r.pick(5) == 0 {
        b.insert(0, i as u8)
    }
    r.alter(&mut b, i);
    inspect("cover", &b);
    for split in [true, false] {
        let expected = if split {
            split_version(&b).map(|(_, n)| n)
        } else {
            number(&b)
        };
        let mut value = [0];
        let ok = crate::k::col_version(&b, split, &mut value).unwrap();
        assert_eq!(
            expected.ok(),
            ok.then_some(value[0]),
            "version {split} {b:?}"
        );
    }
    let present = r.pick(8) != 0;
    let head = crate::original::read_head(present.then_some(b.clone()));
    vector(
        "head",
        &[
            &[present.into(), head.is_ok().into()],
            &head.unwrap_or_default().to_be_bytes(),
            &b,
        ],
    );
    let mut origin = encode_head(OriginHead {
        seq: if r.pick(4) == 0 { 0 } else { x },
        last_op: (r.pick(4) != 0).then(|| OperationId {
            epoch: r.next(),
            counter: r.next(),
        }),
    });
    r.alter(&mut origin, i);
    inspect("origin", &origin);
    let mut fields = [0; 3];
    let code = crate::k::col_origin_decode(&origin, &mut fields).unwrap();
    match decode_head(Some(&origin)) {
        Err(_) => assert_eq!(code, 0, "origin {origin:?}"),
        Ok(head) => {
            assert_eq!(fields[0], head.seq, "origin {origin:?}");
            if let Some(op) = head.last_op {
                assert_eq!(code, 2, "origin {origin:?}");
                assert_eq!(fields[1..], [op.epoch, op.counter], "origin {origin:?}");
            } else {
                assert_eq!(code, 1, "origin {origin:?}");
            }
        }
    }
    let mut shape = x.to_be_bytes().to_vec();
    shape.push(if r.pick(4) == 0 {
        i as u8
    } else {
        r.pick(3) as u8
    });
    shape.extend((r.next() as u32).to_be_bytes());
    let n = r.pick(8) as u32;
    shape.extend(n.to_be_bytes());
    for _ in 0..n {
        shape.extend((r.next() as u32).to_be_bytes());
        shape.extend([r.pick(6) as u8, r.pick(2) as u8])
    }
    if r.pick(2) == 0 {
        shape.extend([0, 1, 2, 3, r.pick(2) as u8])
    }
    r.alter(&mut shape, i);
    inspect("shape", &shape);
    let mut paged = (if r.pick(10) == 0 { 0 } else { x }).to_be_bytes().to_vec();
    paged.push(if r.pick(5) == 0 { i as u8 } else { 2 });
    for _ in 0..2 {
        r.word().write(&mut paged).unwrap()
    }
    paged.extend([i as u8; 32]);
    r.alter(&mut paged, i);
    let mut h = [0; 3];
    let code = crate::k::col_paged_head(&paged, &mut h);
    let expected = match paged_head(&paged) {
        Err(_) => 0,
        Ok(None) => 1,
        Ok(Some((seq, [app, name], digest))) => {
            assert_eq!(
                h,
                [seq, app.len() as u64, (17 + app.len() + name.len()) as u64],
                "paged {paged:?}"
            );
            let end = h[2] as usize;
            let app_len = h[1] as usize;
            assert_eq!(&paged[13..13 + app_len], app);
            assert_eq!(&paged[17 + app_len..end], name);
            assert_eq!(&paged[end..], digest);
            let mut dst = vec![0; paged.len()];
            assert_eq!(
                crate::k::col_paged_encode(seq, app, name, digest, &mut dst),
                Ok(paged.len().try_into().unwrap()),
                "paged {paged:?}"
            );
            assert_eq!(dst, paged);
            2
        }
    };
    assert_eq!(code, Ok(expected), "paged {paged:?}");
}

pub fn search(r: &mut crate::Stream, i: usize) {
    decisions::generated(r, i);
}
