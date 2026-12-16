use super::*;

#[test]
fn codecs_and_callbacks() {
    for backend in BACKENDS {
        let name = backend.label();
        assert_eq!(name, LABELS[backend as usize]);
        assert_eq!(
            BACKENDS[k::bi_parse_backend(name.as_bytes()).unwrap() as usize],
            backend
        );
        assert_eq!(WakeLockSession::new(backend).backend(), backend);
    }
    for (i, field) in FIELDS.iter().enumerate() {
        let mut buf = [0; 32];
        let n = k::bi_field_name(i as u32, &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], field.as_bytes());
    }
    let mut dst = [0; 128];
    let n = k::bi_pack(b"T", b"x", b"", b"\xff", 14, &mut dst).unwrap();
    assert_eq!(
        &dst[..n as usize],
        br#"{"title":"T","text":"x","url":null,"png_bytes":[255]}"#
    );
    let mut parts = [0; 8];
    let mut text = [0; 3];
    assert_eq!(
        k::bi_unpack(&dst[..n as usize], &mut parts, &mut text).unwrap(),
        14
    );
    assert_eq!(&text, b"Tx\xff");
    let result = dispatch_open_url("A:x", &BTreeSet::from(["a".into()]), |url| Err(url.into()));
    assert_eq!(result, Err(OpenUrlError::NoHandler("A:x".into())));
}

#[test]
#[should_panic(expected = "attempt to add with overflow")]
fn exhausted_token() {
    let mut session = WakeLockSession::new(WakeLockBackend::WebScreenWakeLock);
    session.current[2] = u64::MAX;
    session.acquire();
}

#[test]
fn loan_boundaries() {
    for n in [4095usize, 4096, 4097, 8192] {
        let scheme = "A".repeat(n);
        let grant = "a".repeat(n);
        let input = format!("{scheme}:rest");
        let grants = [grant.clone()].into();
        assert_eq!(
            dispatch_open_url(&input, &grants, |v| {
                assert_eq!(v, input);
                Ok(())
            }),
            Ok(())
        );
        assert_eq!(
            dispatch_open_url(&format!("{scheme}:"), &grants, |_| unreachable!()),
            Err(OpenUrlError::InvalidUrl(format!("{scheme}:")))
        );
        assert_eq!(
            dispatch_open_url(&input, &Default::default(), |_| unreachable!()),
            Err(OpenUrlError::SchemeNotGranted(grant))
        );
    }
    for edge in 29..=32 {
        let url = format!("https://{}😀", "x".repeat(edge - 8));
        assert_eq!(
            validate_share_payload(&SharePayload {
                title: None,
                text: None,
                url: Some(url),
                png_bytes: None
            }),
            Ok(())
        );
    }
}

#[test]
fn page_ranges_and_reclamation() {
    let mut s = WakeLockSession::new(WakeLockBackend::AppleIdleTimer);
    s.page_words = 8;
    s.current[2] = u32::MAX as u64 - 2;
    let tokens: Vec<_> = (0..7).map(|_| s.acquire().unwrap()).collect();
    assert_eq!(tokens[2], 1u64 << 32);
    assert_eq!(s.loans.len(), 3);
    for i in [3, 2, 6, 4, 1, 0, 5] {
        assert!(s.is_os_lock_active());
        assert!(s.release(tokens[i]));
        assert!(!s.release(tokens[i]));
    }
    assert!(!s.is_os_lock_active());
    assert!(s.loans.is_empty());
    for _ in 0..10 {
        s.acquire().unwrap();
    }
    s.destroy();
    assert!(s.loans.is_empty());
    assert!(!s.is_os_lock_active());
    assert!(s.acquire().is_none());
}
