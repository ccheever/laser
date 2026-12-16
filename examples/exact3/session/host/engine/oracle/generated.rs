// Build in the reference session API package. It depends on serde_json
// and exact-session-host. No installed adapter participates.
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}

fn main() {
    let mut seed = 0xcafe5eed_u64;
    let (mut count, mut found, mut files) = (0, 0, 0);
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = (seed >> 40) as u8;
        journal_case(i, seed);
        let level = match i % 53 {
            0 => 126,
            1 => 127,
            _ => (seed >> 61) as usize,
        };
        let key = if seed & 16 == 0 {
            "forma"
        } else {
            r#"f\u006frma"#
        };
        let leaf = match i % 11 {
            0 => "true".into(),
            1 => "null".into(),
            2 => r#""""#.into(),
            3 => r#""\uD83C\uDF3F\n\u0000""#.into(),
            4 => format!(r#""\u{:04x}""#, seed & 65535),
            _ => format!(r#""{seed}/α.forma""#),
        };
        let mut s = format!(
            r#"{{"other":{}{}{},"{key}":{leaf}}}"#,
            "[".repeat(level),
            seed,
            "]".repeat(level)
        )
        .into_bytes();
        match i % 13 {
            0 => s = format!(r#"{{"forma":"one","{key}":{leaf}}}"#).into_bytes(),
            1 => s = format!("{{\n \"{key}\" : {leaf} \n}}").into_bytes(),
            2 => s.clear(),
            3 => s.truncate(seed as usize % s.len()),
            4 => s.insert(seed as usize % s.len(), b),
            5 => s = vec![b],
            6 => s = format!(r#"{{"forma":"yes","z":1e{}}}"#, seed % 500).into_bytes(),
            7 => s = format!(r#"{{"forma":"yes","forma":{{"k":{leaf}}}}}"#).into_bytes(),
            _ => {}
        }
        let expected = serde_json::from_slice::<serde_json::Value>(&s).ok();
        let wanted = expected
            .as_ref()
            .and_then(|v| v.get("forma")?.as_str())
            .map(str::as_bytes);
        let mut name = vec![0; s.len()];
        let n = k::se_design(&s, &mut name).unwrap_or_else(|e| panic!("case {i} {s:?} {e:?}"));
        let actual = if n == -2 {
            None
        } else {
            Some(&name[..usize::try_from(n).expect("capacity")])
        };
        assert_eq!(actual, wanted, "case {i} manifest {s:?}");
        found += usize::from(wanted.is_some());

        let mut file = match i % 7 {
            0 => b".exact".to_vec(),
            1 => b".forma".to_vec(),
            2 => vec![b],
            _ => format!("file-{seed}").into_bytes(),
        };
        if i % 7 >= 3 {
            file.insert(0, if b == b'/' { 48 } else { b.max(1) });
        }
        if i % 7 >= 5 {
            file.extend_from_slice(b".forma");
        }
        let directory = seed & 512 != 0;
        let path = Path::new(OsStr::from_bytes(&file));
        let action = if directory && !path.ends_with(".exact") {
            1
        } else if !directory && path.extension() == Some(OsStr::new("forma")) {
            3
        } else {
            2
        };
        assert_eq!(
            k::se_directory(2, 1, false, directory, &file).unwrap(),
            action,
            "case {i} file {file:?}"
        );
        files += usize::from(action == 3);
        let mut digest = [0; 16];
        assert!(k::se_digest(&s, &file, &mut digest).unwrap());
        assert_eq!(
            digest,
            exact_session_host::revision_of(&s, &file).as_bytes(),
            "case {i} {s:?} {file:?}"
        );
        count += 1;
    }
    println!("cases={count} journal={count} designs={found} files={files}");
}

// Compare journal scalars to the original typed events without performing
// arithmetic on their values. Preserve NaN payloads, signed zero and None.
fn journal_case(i: usize, seed: u64) {
    use exact_session_host::{Record, ScrollMotion};
    let bits = [
        0,
        1 << 63,
        1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_0042,
        0xfff0_0000_0000_0001,
    ]
    .get(i)
    .copied()
    .unwrap_or(seed);
    let value = f64::from_bits(bits);
    let mut rows = [0; 21];
    let mut data = [0; 24];
    let mut dst = [0; 6];
    for (n, event) in [
        Record::Clock { by_ms: Some(value) },
        Record::Scroll {
            test_id: "id".into(),
            motion: ScrollMotion::By(value),
        },
        Record::Scroll {
            test_id: "id".into(),
            motion: ScrollMotion::Offset(value),
        },
    ]
    .into_iter()
    .enumerate()
    {
        let (tag, a, b, raw): (u32, &[u8], &[u8], u64) = match event {
            Record::Clock { by_ms: Some(f) } => (8, b"+", b"", f.to_bits()),
            Record::Scroll {
                motion: ScrollMotion::By(f),
                ..
            } => (7, b"id", b"B", f.to_bits()),
            Record::Scroll {
                motion: ScrollMotion::Offset(f),
                ..
            } => (7, b"id", b"O", f.to_bits()),
            _ => unreachable!(),
        };
        assert_eq!(
            k::se_append(&mut rows, &mut data, tag, 99, raw, a, b, b"").unwrap(),
            0,
            "event {i} {bits:x}"
        );
        assert!(k::se_row(&rows, n as u32, &mut dst).unwrap());
        assert_eq!(dst[2], bits, "event {i} {n} {bits:x}");
    }

    let key = k::SesCapability {
        session: seed,
        generation: 0,
        owner: !seed,
        kind: i as u32 % 4,
        ticket: seed.rotate_left(17),
    };
    let released = [
        k::SesCapability {
            session: !seed,
            ..key
        },
        k::SesCapability {
            kind: key.kind ^ 1,
            ..key
        },
        k::SesCapability {
            generation: seed,
            ..key
        },
        key,
    ];
    let pending = &released[..i % 5];
    let want = pending
        .iter()
        .position(|v| {
            v.ticket == key.ticket
                && v.session == key.session
                && v.owner == key.owner
                && v.kind == key.kind
        })
        .map_or(u32::MAX, |n| n as u32);
    assert_eq!(
        k::se_remint(&key, pending).unwrap(),
        want,
        "remint {i} {seed}"
    );
    let other = if i % 2 == 0 { seed } else { !seed };
    assert_eq!(
        k::se_changed(&seed.to_le_bytes(), &other.to_le_bytes()).unwrap(),
        seed != other
    );

    let mut slots = [k::SeStored::default(); 1];
    let mut fields = [k::SeHeader::default(); 1];
    let item = k::SeCompletion {
        key,
        detail: seed as u16 as u32,
        ..Default::default()
    };
    let raw = seed.to_le_bytes();
    let body = &raw[..i % 9];
    assert_eq!(
        k::se_payload(&mut slots, 0, &mut data, &item, body).unwrap(),
        0,
        "body {i} {seed}"
    );
    assert_eq!(
        k::se_header(&mut slots, 0, &mut fields, &mut data, b"x", b"\x00\xce\xb2").unwrap(),
        0,
        "header {i} {seed}"
    );
    let span = |s: k::SesSpan| s.first as usize..s.first as usize + s.count as usize;
    assert_eq!(slots[0].item, item, "item {i} {seed}");
    assert_eq!(&data[span(slots[0].body)], body, "payload {i} {seed}");
    assert_eq!(&data[span(fields[0].name)], b"x");
    assert_eq!(&data[span(fields[0].value)], b"\x00\xce\xb2");
}
