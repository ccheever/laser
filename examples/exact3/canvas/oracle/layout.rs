fn layout(bytes: &[u8], max_lines: u32, max_bytes: u32) {
    let mut data = max_lines.to_le_bytes().to_vec();
    data.extend(max_bytes.to_le_bytes());
    data.extend(bytes);
    let mut expected = vec![];
    for line in describe(bytes, max_lines as usize, max_bytes as usize) {
        blob(&mut expected, line.as_bytes());
    }
    emit("layout", &data, &expected);
}
fn layouts() {
    let mut w = Writer::new();
    w.op(Op::Save, &[]);
    w.op(Op::MoveTo, &[-0.0001, 1.2345]);
    w.op(Op::Composite, &[3.]);
    w.op(Op::Composite, &[30.]);
    w.op(Op::PutImageData, &[0., 0., 2., 1., 5., 6.]);
    let mut v = vec![42.];
    text_operands("a\n\t\r\0'\"\\\u{301}ß🦀\u{80}\u{200d}\u{10ffff}", &mut v);
    v.extend([55296., 0x110000 as f64]);
    w.op(Op::Image, &v);
    w.op(
        Op::LineDash,
        &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0., f64::MAX],
    );
    let b = w.finish();
    for i in [0, 1, 2, 5, 7, 8, 100] {
        for j in [0, 3, 4, 5, 15, 16, 17, 42, 1000] {
            layout(&b, i, j);
        }
    }
    layout(&b[..12], 5, 64);
    layout(b"bad", 0, 0);
    let mut seed = 1187u32;
    for _ in 0..32 {
        let mut w = Writer::new();
        let mut ops = vec![0., 1., 1., 0.];
        for _ in 0..16 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ops.push((seed % 0x110000) as f64);
        }
        w.op(Op::FillText, &ops);
        layout(&w.finish(), 3, 1024);
    }
}

fn list_api() {
    for i in 0..=100u32 {
        let mut result = vec![];
        if let Some(op) = Op::from_code(i) {
            result.push(op.arity().map(|v| v as u8).unwrap_or(254));
            result.extend(op.name().as_bytes());
        }
        emit("opcode", &i.to_le_bytes(), &result);
    }
    for s in ["", "𝄞", "a\0B\n𝄞", "βa", "\u{301}", "\u{10ffff}"] {
        let mut words = vec![2.];
        text_operands(s, &mut words);
        let mut w = Writer::new();
        w.op(Op::Image, &words);
        let raw = w.finish();
        let r = records(&raw).unwrap()[0];
        let mut answer = doubles(&words[1..]);
        blob(&mut answer, text_at(&r, 1).as_bytes());
        emit("scalars", s.as_bytes(), &answer);
    }
    for msg in ["", "arbitrary π", "bad header"] {
        emit(
            "malformed",
            msg.as_bytes(),
            Malformed(msg.to_owned()).to_string().as_bytes(),
        );
    }
}
