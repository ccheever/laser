fn tokens() {
    for text in [
        "",
        "jump",
        "ring",
        "bell",
        "hello world",
        "a%/;\n",
        "X_0.7-/",
        "é 🦀",
        "\0",
    ] {
        let mut sim = still();
        let mut r = Recorder::start(&sim, 1).unwrap();
        sim.input(InputEvent {
            kind: InputKind::Pressed(text.into()),
            ..press(0)
        })
        .unwrap();
        sim.step(1);
        r.observe(&sim).unwrap();
        let c = r.finish().unwrap();
        let plain = c.to_text().unwrap();
        let name = plain
            .lines()
            .find_map(|l| l.split_once(" press "))
            .unwrap()
            .1;
        let args = plain
            .lines()
            .find_map(|l| l.strip_prefix("arguments "))
            .unwrap();
        for (is_name, src, expected) in [
            (1, text.as_bytes(), name),
            (0, &c.header().initial_arguments[..], args),
        ] {
            let mut w = exact_game_data::Writer::new();
            w.u8(is_name);
            w.bytes(src);
            w.raw(expected.as_bytes());
            vector("token", w.as_bytes());
        }
    }
}
fn lines(c: &Capsule) {
    let binary = c.encode();
    let mut r = exact_game_data::Reader::new(&binary[8..]);
    let mut current = 0;
    let mut started = false;
    for line in c.to_text().unwrap().lines().skip(1) {
        let mut w = exact_game_data::Writer::new();
        let tag = r.u16().unwrap();
        let required = r.bool().unwrap();
        let data = r.bytes().unwrap();
        w.u32(0);
        w.u32(u32::from(tag));
        w.u32(u32::from(required));
        w.u64(current);
        w.u8(u8::from(started));
        w.bytes(data);
        w.raw(line.as_bytes());
        vector("line", w.as_bytes());
        let mut rendered = exact_game_data::Writer::new();
        if matches!(tag, 21 | 22 | 256..=511) {
            let body = line.splitn(4, ' ').nth(3).unwrap();
            for event in body.split(" ; ") {
                rendered.str(event);
            }
        }
        let mut w = exact_game_data::Writer::new();
        w.u32(tag.into());
        w.u64(current);
        w.bytes(data);
        w.bytes(rendered.as_bytes());
        w.raw(line.as_bytes());
        vector("printed", w.as_bytes());
        if tag == 20 {
            current = exact_game_data::decode(data).unwrap();
            started = true;
        }
    }
    assert!(r.is_empty());
}
fn bad_lines() {
    for fields in [
        "",
        "0",
        "0 0 0",
        "+-2 4",
        "1 18446744073709551616",
        "  1 \t 2",
        "1\u{a0}2",
    ] {
        let e = Capsule::from_text(&format!("exact3-capsule-4\nidentity {fields}\n")).unwrap_err();
        let mut row = e.code()[1..].parse::<u32>().unwrap().to_le_bytes().to_vec();
        row.extend(fields.as_bytes());
        vector("identity", &row);
    }
    for line in [
        "",
        "0 hash 3",
        "0 p0 #1",
        "crashed extra",
        "optional 42",
        "optional 65536 aa",
        "optional -1 x",
        "through 18446744073709551616",
        "rate 4294967296",
        "rate +",
        "end 3 ",
        "unknown",
        "0 tick extra",
        "0 tick\n0 p256 #1",
        "0 tick\n0 p1 1",
        "0 tick\n0 p1 #",
        "0 tick\n0 p1 #18446744073709551616",
        "0 tick\n1 chain 1",
        "0 tick\n0 emitted -1",
    ] {
        let error = Capsule::from_text(&format!("exact3-capsule-4\n{line}\n"))
            .err()
            .unwrap();
        let mut w = exact_game_data::Writer::new();
        w.u32(error.code()[1..].parse().unwrap());
        w.u32(0);
        w.u32(0);
        w.u64(0);
        w.u8(u8::from(line.contains('\n')));
        w.bytes(&[]);
        w.raw(line.rsplit('\n').next().unwrap().as_bytes());
        vector("line", w.as_bytes());
    }
}
fn checkpoint_lines() {
    let mut sim = still();
    let mut r = Recorder::start(&sim, 1).unwrap();
    r.checkpoints_every(1);
    for _ in 0..3 {
        sim.step(1);
        r.observe(&sim).unwrap();
    }
    let c = r.finish().unwrap();
    assert!(c
        .to_text()
        .unwrap()
        .lines()
        .any(|s| s.starts_with("checkpoint ")));
    lines(&c);
}

// Preserve noncanonical spellings. A to_text round trip normalizes
// leading plus signs before the K decoder can see them.
fn text_edges(legacy: &[u8]) {
    let lines = Capsule::decode(legacy).unwrap().to_text().unwrap();
    let original = lines.lines().find(|l| l.starts_with("arguments ")).unwrap();
    for spelling in [
        "0b000000", "+b000000", "0b0000+0", "+B+0+0+0", "b+000000", "++000000", "+g000000", "+",
    ] {
        let input = lines.replacen(original, &format!("arguments {spelling}"), 1);
        let mut w = exact_game_data::Writer::new();
        w.u8(2);
        match Capsule::from_text(&input) {
            Ok(c) => {
                w.u32(0);
                w.bytes(&c.header().initial_arguments);
            }
            Err(e) => {
                w.u32(e.code()[1..].parse().unwrap());
                w.bytes(&[]);
            }
        }
        w.raw(spelling.as_bytes());
        vector("token", w.as_bytes());
    }
    // This is the count in text::frame before individual events are
    // decoded. Two matches cannot share a space.
    for body in [
        "",
        "a",
        " ; ",
        "a ; b",
        "a ; ; b",
        "a ;  ; b",
        "a ; ; ; b",
        "a ; ",
        " ; b",
        "a ;b",
        "a; b",
    ] {
        let mut w = exact_game_data::Writer::new();
        w.u8(3);
        w.u32(if body.is_empty() {
            0
        } else {
            body.matches(" ; ").count() as u32 + 1
        });
        w.raw(body.as_bytes());
        vector("token", w.as_bytes());
    }
}
