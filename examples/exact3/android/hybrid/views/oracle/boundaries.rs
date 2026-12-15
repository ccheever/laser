#[test]
fn ah_view_boundary() {
    assert_eq!(Java_exact_android_ExactNativeViewHost_nativeCapability(), 1);
    for s in ["", "\0", "map", "map\0", "\0{}", "x\0a\0b", "🚲\0\n"] {
        let (a, b) = split_payload(s);
        let (tag, props) = s.split_once('\0').unwrap_or((s, ""));
        assert_eq!(a, tag);
        assert_eq!(b, if props.is_empty() { "{}" } else { props });
    }
    let mut b = NATIVE_VIEW_TAIL_MAGIC.to_le_bytes().to_vec();
    b.push(1);
    for v in [2u32, 99, 4, 2, 7, 3] {
        b.extend(v.to_le_bytes());
    }
    b.extend(b"map");
    b.extend(2u32.to_le_bytes());
    b.extend(b"{}");
    for v in [2u32, 0, 0] {
        b.extend(v.to_le_bytes());
    }
    assert!(decode_native_views_tail(&b).is_some());
    for i in 0..b.len() {
        assert!(decode_native_views_tail(&b[..i]).is_none());
    }
    for (i, c) in [
        (0, 0),
        (4, 2),
        (5, 255),
        (13, 99),
        (21, 4),
        (25, 255),
        (29, 255),
        (32, 255),
        (36, 255),
        (38, 7),
    ] {
        let mut copy = b.clone();
        copy[i] = c;
        assert!(decode_native_views_tail(&copy).is_none(), "{i}");
    }
    b.push(0);
    assert!(decode_native_views_tail(&b).is_none());
}
