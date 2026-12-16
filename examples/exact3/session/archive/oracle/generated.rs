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
    let mut windows = 0;
    let mut prefixes = 0;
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
        let mut used = [0];
        let mut rebased = [0; 5];
        let base = (1u64 << 32) + i as u64;
        let window = ffi::ses_archive_window(
            &data,
            base,
            true,
            &mut rebased,
            &mut words,
            &mut text,
            &mut scratch,
            &mut used,
        )
        .unwrap();
        assert_eq!(window == 5, line.is_some(), "window {i} {data:?}");
        if window == 5 {
            assert_eq!(used[0] as usize, data.len(), "length {i} {data:?}");
            let mut expected = rows;
            expected[3] += base;
            assert_eq!(rebased, expected, "offset {i} {data:?}");
        } else {
            assert_eq!(used[0], 0, "refusal {i} {data:?}");
        }
        windows += 1;
        // The same bytes in a non-final loan. Rust independently finds
        // the last complete newline and checks the one available row.
        let end = data.iter().rposition(|b| *b == 10).map(|p| p + 1);
        let prefix = ffi::ses_archive_window(
            &data,
            base,
            false,
            &mut rebased,
            &mut words,
            &mut text,
            &mut scratch,
            &mut used,
        )
        .unwrap();
        if let Some(end) = end {
            let first = &data[..end - 1];
            let record = if first.contains(&10) {
                None
            } else {
                serde_json::from_slice::<SpillRecord>(first).ok()
            };
            assert_eq!(prefix == 5, record.is_some(), "prefix {i} {data:?}");
            if let Some((cap, why, seq)) = record {
                assert_eq!(used[0] as usize, end, "prefix length {i} {data:?}");
                assert_eq!(
                    rebased,
                    [
                        cap.ticket,
                        cap.generation,
                        seq,
                        base,
                        if why.is_some() { first.len() as u64 } else { 0 }
                    ],
                    "prefix row {i} {data:?}"
                );
            } else {
                assert_eq!((prefix, used[0]), (-2, 0), "prefix rejection {i} {data:?}");
            }
        } else {
            assert_eq!((prefix, used[0]), (-3, 0), "prefix retry {i} {data:?}");
        }
        prefixes += 1;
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
    println!(
        "encoded={encoded} segments={segments} windows={windows} prefixes={prefixes} valid={valid} invalid={invalid}"
    );
}
