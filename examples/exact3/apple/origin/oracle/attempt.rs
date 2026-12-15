#[test]
fn ao_samples_attempt() {
    for why in [
        Why::Store(Refused::Store(Refusal::Busy)),
        Why::Store(Refused::Store(Refusal::Full)),
        Why::Silent,
        Why::AccountDirectory,
        Why::Envelope("a\0\0é\0".into()),
        Why::Engine("bad".into()),
    ] {
        let r = StartRefused {
            name: "notes".into(),
            path: "/".into(),
            why,
        };
        let later = r.retry() == Retry::Later;
        let busy = matches!(r.why, Why::Store(Refused::Store(Refusal::Busy)));
        let text = r.message();
        let Phase::Refused(c, retry) = Phase::from(r) else {
            panic!()
        };
        println!("AO retry {later} {busy} {}", retry as u32);
        println!(
            "AO message {} {}",
            crate::hex(text.as_bytes()),
            crate::hex(c.as_bytes_with_nul())
        );
    }
}

#[test]
fn ao_samples_path() {
    for bytes in [
        b"".as_slice(),
        b"/",
        b"a\xff",
        b"\xe0\xa0b",
        b"a\xc2",
        b"\xf0\x9f\x8c",
        "筆🌍".as_bytes(),
        b"\xc1\xa0.",
    ] {
        let input = std::ffi::CString::new(bytes).unwrap();
        let path = unsafe { host_path(input.as_ptr()) };
        println!(
            "AO path {} {}",
            crate::hex(bytes),
            crate::hex(path.to_str().unwrap().as_bytes())
        );
    }
}

// The public deadline only spans two seconds. Exercise the full
// Duration narrowing used by that entry independently of Instant.
#[test]
fn ao_samples_remaining() {
    for (seconds, nanos) in [
        (0, 0),
        (2, 1),
        (18_446_744_073, 709_551_615),
        (18_446_744_073, 709_551_616),
        (18_446_744_073, 709_551_617),
        (18_446_744_074, 0),
        (1 << 40, 12),
        (u64::MAX, 999_999_999),
    ] {
        let d = std::time::Duration::new(seconds, nanos);
        println!("AO remaining {seconds} {nanos} {}", remaining(Some(d)));
    }
}
