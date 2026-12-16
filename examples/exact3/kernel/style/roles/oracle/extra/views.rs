fn main() {
    let none = KsPackedColor { tag: 7, bits: 0 };
    let v = KsPackedColor { tag: 3, bits: 1 };
    let fixed = KsPackedColor {
        tag: 0,
        bits: 0x11223344,
    };
    let role = KsPackedColor { tag: 2, bits: 0 };
    let mut buf = [0; 128];
    let wide = KsWideValue {
        dark: u32::MAX,
        ..Default::default()
    };
    let row = ks_roles_attach(v, fixed, &wide, &[], 1, b"blue", b"red", &mut buf[..8]).unwrap();
    assert_eq!(row.flags, 4);
    assert_eq!(row.value, fixed);
    assert_eq!(&buf[1..8], b"bluered");
    let short = ks_roles_attach(v, fixed, &wide, &[], 1, b"blue", b"red", &mut buf[..7]).unwrap();
    assert_eq!(short.tag, 0);
    let mut rows = [KsPaintRow::default(); 3];
    assert!(ks_roles_layers(&[65536], &[0], &[fixed.bits], &mut rows).unwrap());
    let n = ks_roles_render(none, &rows[..1], &[], false, false, false, &mut buf).unwrap();
    assert!(n > 6 && buf.starts_with(b":root{"));
    let reports = [
        KsReportedColor {
            kind: 0,
            id: 0,
            dark: 0,
            rgba: 15,
        },
        KsReportedColor {
            kind: 0,
            id: 0,
            dark: 1,
            rgba: 27,
        },
    ];
    assert_eq!(ks_roles_composite(&mut rows, 1, &reports).unwrap(), 1);
    assert_eq!((rows[0].light, rows[0].dark, rows[0].flags), (15, 27, 3));
    let mut fields = [77; 9];
    assert_eq!(
        ks_roles_parse_platform(b"-exact-platform-color(wrong)", &mut fields, &mut buf).unwrap(),
        -1
    );
    assert_eq!(fields, [77; 9]);
    let read = |c, mode, index| {
        ks_roles_request(&[65536, 65536], &[3, 0], &[1, 5], c, mode, index).unwrap()
    };
    assert_eq!(read(none, 0, 0), v);
    assert_eq!(read(none, 0, 1), none);
    assert_eq!(read(role, 2, 0), v);
    assert_eq!(read(role, 3, 0), v);
    let items = [KsPlatformColor {
        text: 9,
        ..Default::default()
    }; 2];
    let handle =
        |first, count| ks_roles_platform_handle(KsSpan { first, count }, &items, 0).unwrap();
    assert_eq!(handle(1, 1), 9);
    assert_eq!(handle(1, 2), u32::MAX);
    assert_eq!(handle(3, 1), u32::MAX);
}
