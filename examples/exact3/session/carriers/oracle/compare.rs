include!("channel.rs");

fn main() {
    let mut seed = 0xe091e49f4c8d7a31u64;
    let mut invalid = 0;
    let mut accepted = 0;
    let mut data = [0u8; 40];
    let mut buf = [0u8; 256];
    for i in 0..1000000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        for (j, b) in data.iter_mut().enumerate() {
            *b = seed.rotate_left(j as u32) as u8;
            if seed & 1 == 0 {
                *b &= 127;
            }
        }
        let part = &data[..(seed % 41) as usize];
        let (s, w, t) = match i % 3 {
            0 => (part, "é".as_bytes(), &b"exit"[..]),
            1 => (&b"greet"[..], part, &b""[..]),
            _ => (&b""[..], &b"reason"[..], part),
        };
        let tag = i % 6;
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
    println!("{accepted} {invalid}");
}
