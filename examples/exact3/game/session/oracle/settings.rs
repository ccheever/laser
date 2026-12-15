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
                result.map_or(u32::MAX, |_| u32::try_from(source.volumes().len()).unwrap())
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
    // Independently observe the provider response, then let the real
    // decoder decide whether it or the following volume fault wins.
    for text in ["?", ""] {
        let parse = Bindings::parse(text);
        let mut prefix = sample[..14].to_vec();
        prefix[9] = 1;
        prefix[10..14].copy_from_slice(&u32::try_from(text.len()).unwrap().to_le_bytes());
        prefix.extend_from_slice(text.as_bytes());
        for tail in [vec![], vec![1, 0, 0, 0], vec![0, 0, 0, 0, 1]] {
            let mut wire = prefix.clone();
            wire.extend(tail);
            let message = PlayerSettings::decode(&wire).unwrap_err().to_string();
            let code = if message.contains("the bytes end early") {
                2
            } else if message.contains("the volume count exceeds") {
                6
            } else if message.contains("bytes follow") {
                7
            } else {
                assert!(message.contains(&parse.as_ref().unwrap_err().to_string()));
                10
            };
            writeln!(
                w,
                "binding_failure {} {} {code}",
                hex(&wire),
                parse.is_err()
            )
            .unwrap();
        }
    }
    let mut late = sample.clone();
    late[26..28].copy_from_slice(&1001u16.to_le_bytes());
    late.push(0);
    bytes.push(late.clone());
    late[14] = 2;
    bytes.push(late);
    bytes.push([&sample[..10], &u32::MAX.to_le_bytes()].concat());
    bytes.push([&sample[..14], &u32::MAX.to_le_bytes()].concat());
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
// Run the four original Session methods over a host that records a binding
// operation and can refuse it. Payload numbers stand for owned handles.
mod restoration {
    use std::io::Write;
    struct PlayerSettings {
        bindings: Option<u32>,
        volumes: Vec<Volume>,
    }
    type Volume = u64;
    type Refusal = ();
    struct Rules {
        bindings: Option<u32>,
        volumes: Vec<Volume>,
        fail: bool,
        called: u32,
    }
    impl Rules {
        fn settings_bindings(&self) -> Option<u32> {
            self.bindings
        }
        fn devices(&mut self, b: u32) -> Result<(), Refusal> {
            self.called = 1;
            self.set(b)
        }
        fn rebind(&mut self, b: u32) -> Result<(), Refusal> {
            self.called = 2;
            self.set(b)
        }
        fn set(&mut self, b: u32) -> Result<(), Refusal> {
            if self.fail {
                return Err(());
            }
            self.bindings = Some(b);
            Ok(())
        }
    }
    include!("restore_methods.rs");
    pub fn cases(w: &mut impl Write) {
        for bits in 0..16 {
            let (present, installed, only, fail) =
                (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, bits & 8 != 0);
            let mut host = Rules {
                bindings: installed.then_some(10),
                volumes: vec![15, 300],
                fail,
                called: 0,
            };
            let settings = PlayerSettings {
                bindings: present.then_some(20),
                volumes: vec![29, 700],
            };
            let failed = if only {
                host.restore_volumes(settings);
                false
            } else {
                host.restore_settings(settings).is_err()
            };
            let now = host.settings();
            assert_eq!(now.volumes, host.volumes());
            writeln!(
                w,
                "restore {present} {installed} {only} {fail} {} {failed} {} {} {}",
                host.called,
                now.bindings.unwrap_or(0),
                now.volumes[0],
                now.volumes[1]
            )
            .unwrap();
        }
    }
}
