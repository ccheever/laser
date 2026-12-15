use exact_game_session::{Bindings, PlayerSettings};
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn settings(w: &mut impl Write) {
    let mut bytes = vec![b"not settings".to_vec()];
    for key in [None, Some("KeyD"), Some("ArrowRight")] {
        let mut source = PlayerSettings::new(key.map(|k| {
            let mut b = Bindings::new();
            b.bind_action(Player(0), "right", k).unwrap();
            b
        }));
        bytes.push(source.encode());
        for (bus, level) in [
            (9, 250),
            (2, 700),
            (9, 600),
            (0, 375),
            (u64::MAX, 1000),
            (7, 1001),
        ] {
            let result = source.set_volume(bus, level);
            writeln!(
                w,
                "volume {bus} {level} {}",
                result.map_or(u32::MAX, |_| source.volumes().len() as u32)
            )
            .unwrap();
            bytes.push(source.encode());
        }
    }
    let mut example = PlayerSettings::default();
    example.set_volume(11, 22).unwrap();
    let sample = example.encode();
    for n in 0..sample.len() {
        bytes.push(sample[..n].to_vec());
    }
    for i in 0..sample.len() {
        let mut x = sample.clone();
        x[i] = 255;
        bytes.push(x);
    }
    let mut extra = sample.clone();
    extra.push(0);
    bytes.push(extra);
    let mut duplicate = sample.clone();
    duplicate[14] = 2;
    duplicate.extend_from_slice(&sample[18..]);
    duplicate[36] = 42;
    bytes.push(duplicate);
    for b in [255, 32] {
        let mut v = sample.clone();
        v[10] = 1;
        v.insert(14, b);
        bytes.push(v);
    }
    for b in bytes {
        let answer = match PlayerSettings::decode(&b) {
            Ok(s) => format!("0 {}", hex(&s.encode())),
            Err(e) => {
                let message = e.to_string();
                let reasons = [
                    "the header or version differs",
                    "the bytes end early",
                    "the bindings flag is neither zero nor one",
                    "bindings are not UTF-8",
                    "absent bindings have bytes",
                    "the volume count exceeds the bytes left",
                    "bytes follow the last volume",
                    "is over 1000",
                ];
                (1 + reasons.iter().position(|r| message.contains(r)).unwrap()).to_string()
            }
        };
        writeln!(
            w,
            "settings {} {answer}",
            if b.is_empty() { "-".into() } else { hex(&b) }
        )
        .unwrap();
    }
}
