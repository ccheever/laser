// Exercise every Unicode scalar against the actual DoorError Debug impl.
// At each batch boundary, read the ordered selection and test one overflow.
fn check_assets() -> usize {
    use exact_module_door::DoorError;
    let mut s = [0, 1, 64, 0, 0, 0];
    let mut rows = [k::PhAsset::default(); 64];
    let mut ids = [0; 64 * 256];
    let mut dst = [0; 64 * 321 + 2];
    // Keep storage loans independently short. Even a one-byte ID needs
    // a whole 256-byte slot. A refused append cannot change the header.
    for (nr, nb) in [(0, 256), (1, 255)] {
        let before = s;
        assert!(!k::ph_publish(&mut s, &mut rows[..nr], &mut ids[..nb], b"a", 1).unwrap());
        assert_eq!(before, s);
        assert_eq!(ids[0], 0);
        s[3] = 1;
        rows[0] = k::PhAsset { kind: 1, size: 1 };
        ids[0] = b'a';
        assert_eq!(
            k::ph_settle(&s, &rows[..nr], &ids[..nb], &[], &[], true, true, &mut dst).unwrap(),
            u32::MAX - 1
        );
        s[3] = 0;
        ids[0] = 0;
    }
    s[5] = 1;
    let end = b"SessionDestroyed { session_id: ".len();
    for len in [end - 1, end, end + 1] {
        assert_eq!(
            k::ph_settle(&s, &rows, &ids, &[], &[], true, true, &mut dst[..len]).unwrap(),
            u32::MAX
        );
    }
    s[5] = 0;
    let end = b"Custom { code: \"x".len();
    assert_eq!(
        k::ph_settle(&s, &rows, &ids, b"x", b"m", true, true, &mut dst[..end]).unwrap(),
        u32::MAX
    );
    assert_eq!(
        k::ph_settle(&s, &rows, &ids, b"\xff", b"m", true, true, &mut dst).unwrap(),
        u32::MAX - 1
    );

    let mut items = vec![];
    let mut steps = 0;
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        let message = format!("unsupported photos operation `{scalar}`");
        let code = "UnknownOperation";
        let n = k::ph_settle(
            &s,
            &rows,
            &ids,
            code.as_bytes(),
            message.as_bytes(),
            true,
            true,
            &mut dst,
        )
        .unwrap() as usize;
        let expected = DoorError::Custom {
            code: code.into(),
            message,
        };
        assert_eq!(&dst[..n], format!("{expected:?}").as_bytes(), "{scalar:?}");
        steps += 1;
        let id = if steps % 64 == 0 {
            "x".repeat(256)
        } else {
            format!("a-{}", scalar as u32)
        };
        let kind = if steps % 3 == 0 {
            MediaKind::Video
        } else {
            MediaKind::Image
        };
        assert!(
            k::ph_publish(&mut s, &mut rows, &mut ids, id.as_bytes(), kind as u32 + 1).unwrap()
        );
        items.push(json!({"id":id,"kind":kind}));
        if items.len() == 64 {
            assert!(!k::ph_publish(&mut s, &mut rows, &mut ids, b"late", 1).unwrap());
            let n = k::ph_settle(&s, &rows, &ids, &[], &[], true, true, &mut dst).unwrap() as usize;
            assert_eq!(&dst[..n], serde_json::to_string(&items).unwrap().as_bytes());
            s[0] = u64::MAX - steps as u64;
            s[5] = 1;
            let n = k::ph_settle(&s, &rows, &ids, &[], &[], true, true, &mut dst).unwrap() as usize;
            let expected = DoorError::SessionDestroyed { session_id: s[0] };
            assert_eq!(&dst[..n], format!("{expected:?}").as_bytes());
            items.clear();
            s[5] = 0;
            s[3] = 0;
        }
    }
    steps
}
