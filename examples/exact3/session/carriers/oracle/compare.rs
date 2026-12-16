include!("channel.rs");

fn main() {
    let mut seed = 0xe091e49f4c8d7a31u64;
    let mut invalid = 0;
    let mut accepted = 0;
    let mut data = [0u8; 40];
    // Include boundary scalars and malformed UTF-8 in every argument
    // position. Long loans exercise multiple continuation cells.
    let pieces: &[&[u8]] = &[
        b"", b"\0", b"\r\n", b"\x7f", b"\xc2\x80", b"\xdf\xbf", b"\xe0\xa0\x80",
        b"\xed\x9f\xbf", b"\xee\x80\x80", b"\xef\xbf\xbf", b"\xf0\x90\x80\x80",
        b"\xf4\x8f\xbf\xbf", b"\xc0\x80", b"\xe0\x9f\xbf", b"\xed\xa0\x80", b"\xf0\x8f\xbf\xbf",
        b"\xf4\x90\x80\x80", b"\xf5", b"\xff", b"\x80", b"\xc2", b"\xf0\x90", b"\xef\xbb\xbf",
    ];
    let mut composed = Vec::new();
    let mut buf = [0u8; 4096];
    let mut saved = 0;
    let mut rejected = 0;
    let mut h = [0u64; 512];
    assert!(ses_carrier_new(&mut h, true).unwrap());
    for i in 0..1000000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        for (j, b) in data.iter_mut().enumerate() {
            *b = seed.rotate_left(j as u32) as u8;
            if seed & 1 == 0 {
                *b &= 127;
            }
        }
        let part = if i % 50000 == 0 || i % 7 == 0 {
            composed.clear();
            if i % 50000 == 0 {
                composed.resize(2000, b'z');
            }
            for j in 0..=seed%6 {
                let k = seed.rotate_left((j * 11) as u32) % pieces.len() as u64;
                composed.extend_from_slice(pieces[k as usize]);
            }
            composed.as_slice()
        } else {
            &data[..(seed % 41) as usize]
        };
        // The transport key differs from the journal ticket. Use a
        // single mailbox across inputs to exercise release and reuse.
        let row = [seed, !seed, seed.reverse_bits(), seed >> 62, seed ^ 1];
        let slot = ses_carrier_ask(&mut h, seed, false).unwrap();
        assert!(slot >= 16, "{i} {part:?}");
        let status = ses_carrier_save(&mut h, slot, &row, part).unwrap();
        assert_eq!(ses_carrier_cancel(&mut h, seed).unwrap(), u64::from(slot));
        let mut out = [0; 5];
        if std::str::from_utf8(part).is_ok() {
            assert_eq!(status, 1, "{i} {part:?}");
            if !part.is_empty() {
                let short = &mut buf[..part.len() - 1];
                assert_eq!(
                    ses_carrier_take(&mut h, slot, &mut out, true, short).unwrap(),
                    part.len() as u64 + 1,
                    "{i} {part:?}"
                );
            }
            assert_eq!(
                ses_carrier_take(&mut h, slot, &mut out, true, &mut buf).unwrap(),
                1,
                "{i} {part:?}"
            );
            assert_eq!(&buf[..part.len()], part, "{i} {part:?}");
            assert_eq!(out, row, "{i} {part:?}");
            saved += 1;
        } else {
            assert_eq!(status, 0, "{i} {part:?}");
            rejected += 1;
        }
        assert_eq!(
            ses_carrier_take(&mut h, slot, &mut out, true, &mut buf).unwrap(),
            0,
            "{i} {part:?}"
        );
        let (s, w, t) = match i % 3 {
            0 => (part, "é".as_bytes(), &b"exit"[..]),
            1 => (&b"greet"[..], part, &b""[..]),
            _ => (&b""[..], &b"reason"[..], part),
        };
        let tag = (i / 3) % 6;
        let expected=match (std::str::from_utf8(s),std::str::from_utf8(w),std::str::from_utf8(t)) {
            (Ok(s),Ok(w),Ok(t))=>Some(match tag {
                0=>format!("{s}: {w}"),
                1=>format!("the carrier ended ({w}; {t}); the next call starts another"),
                2=>"An origin collection requires the collection host. Open it with the collection host entry point.".to_owned(),
                3=>"Both app.ts and data/Cargo.toml exist. Keep one app source implementation.".to_owned(),
                4=>"Register an app.ts module carrier.".to_owned(),
                _=>"The app.ts module thread closed. Reopen the session.".to_owned(),
            }),
            _=>None,
        };
        let len = ses_carrier_message(tag, s, w, t, &mut buf).unwrap();
        if let Some(text) = expected {
            assert_eq!(len, text.len() as u64, "{i} {part:?}");
            assert_eq!(&buf[..len as usize], text.as_bytes(), "{i} {part:?}");
            accepted += 1;
        } else {
            assert_eq!(len, u64::MAX, "{i} {part:?}");
            invalid += 1;
        }
    }
    println!("{accepted} {invalid} {saved} {rejected}");
}
