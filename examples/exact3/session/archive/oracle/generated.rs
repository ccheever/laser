fn generated() {
    let mut seed = 0x20261215abcdu64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut valid = 0;
    let mut invalid = 0;
    let mut encoded = 0;
    let mut segments = 0;
    let mut words = vec![0; 4096];
    let mut text = vec![0; 4096];
    let mut scratch = vec![0; 4096];
    let mut dst = vec![0; 4096];
    for i in 0..1_000_000 {
        let n = next();
        let kind = match n % 4 {
            0 => Kind::OneShot,
            1 => Kind::Subscription,
            2 => Kind::Durable(Recovery::Idempotent),
            _ => Kind::Durable(Recovery::Unknown),
        };
        let mut e = make_entry(next(), next(), &format!("{}-\n\u{0}\u{1b}\\\"π🌲", n));
        e.capability.kind = kind;
        e.capability.session = next();
        e.capability.owner = next();
        if n & 4 != 0 {
            e.why.settled = None;
        }
        if n & 8 != 0 {
            e.why.from = None;
        }
        let seq = next();
        let tape = values::Tape::from_entry(&e, seq);
        let mut full = serde_json::to_vec(&(&e.capability, Some(&e.why), seq)).unwrap();
        full.push(10);
        let mut small =
            serde_json::to_vec(&(&e.capability, Option::<Requested>::None, seq)).unwrap();
        small.push(10);
        let half = match i % 5 {
            0 => full.len(),
            1 => full.len() - 1,
            2 => small.len(),
            3 => small.len() - 1,
            _ => next() as usize % 1024,
        };
        let expected = if full.len() <= half {
            &full[..]
        } else if small.len() <= half {
            &small[..]
        } else {
            &[][..]
        };
        let wrote =
            ffi::ses_archive_encode(&tape.words, &tape.text, half as u64, &mut dst).unwrap();
        assert!(
            wrote == expected.len() as i64 && expected == &dst[..expected.len()],
            "encode {i} {full:?}"
        );
        encoded += 1;
        let mut data = if n & 16 != 0 { small } else { full };
        let at = next() as usize % data.len();
        match i % 16 {
            0 => data.truncate(at),
            1 => data[at] = 0xff,
            2 => data[at] = (i / 16) as u8,
            3 => {
                data.insert(at, 10);
            }
            4 => {
                data.remove(at);
            }
            5 => data.extend_from_slice(b"\n"),
            6 => {
                data.insert(at, b' ');
            }
            7 => {
                data.splice(2..2, b"\"extra\":[[{\"secret\":-1.0e2}]],".iter().copied());
            }
            8 => {
                data.splice(2..2, b"\"ticket\":3,".iter().copied());
            }
            9 => {
                data.splice(2..2, b"\"x\":\"\\ud800\",".iter().copied());
            }
            10 => {
                data.insert(at, b'\\');
            }
            11 => {
                data[at] = 0;
            }
            12 => {
                data.splice(2..2, b"\"x\":[], ".iter().copied());
            }
            13 => {
                data.splice(2..2, b"\"x\":{}, ".iter().copied());
            }
            14 => {
                data = data[..data.len() - 1].to_vec();
            }
            _ => {}
        }
        let reference = std::str::from_utf8(&data)
            .ok()
            .and_then(|s| serde_json::from_str::<SpillRecord>(s).ok());
        let rc = ffi::ses_archive_decode(&data, &mut words, &mut text, &mut scratch).unwrap();
        assert_eq!(
            rc > 0,
            reference.is_some(),
            "decode {i} {:?} {data:?}",
            String::from_utf8_lossy(&data)
        );
        if let Some(expected) = reference {
            let got = values::Tape {
                words: words[..rc as usize].into(),
                text: text.clone(),
            }
            .unpack();
            assert_eq!(got, expected, "payload {i} {data:?}");
            valid += 1;
        } else {
            invalid += 1;
        }
        let mut rows = [0; 5];
        let result =
            ffi::ses_archive_segment(&data, &mut rows, &mut words, &mut text, &mut scratch)
                .unwrap();
        let line = std::str::from_utf8(&data).ok().and_then(|s| {
            let mut lines = s.lines();
            let first = lines.next()?;
            if lines.next().is_some() {
                return None;
            }
            serde_json::from_str::<SpillRecord>(first).ok()
        });
        assert_eq!(result == 5, line.is_some(), "segment {i} {data:?}");
        if let Some((cap, why, expected_seq)) = line {
            assert_eq!(
                &rows[..3],
                &[cap.ticket, cap.generation, expected_seq],
                "row {i} {data:?}"
            );
            assert_eq!(rows[4] > 0, why.is_some());
        }
        segments += 1;
    }
    println!("encoded={encoded} segments={segments} valid={valid} invalid={invalid}");
}
