// Large row loans cannot be stack arrays in K. Probe the exported ABI directly.

fn main() {
    let mut rows = vec![KsPlatformColor::default(); 1025];
    let mut lengths = vec![0; 1024];
    let mut tags = vec![0; 1024];
    let mut bits = vec![0; 1024];
    let fields = [0, 0, 0, 0, 0, 0, 1, 12, 34];
    assert!(ks_roles_intern(
        &mut rows,
        &mut lengths,
        &mut tags,
        &mut bits,
        0,
        &fields,
        b"x",
        0,
        b""
    )
    .is_err());
    assert!(ks_roles_intern(
        &mut rows[..1024],
        &mut lengths,
        &mut tags,
        &mut bits[..1],
        0,
        &fields,
        b"x",
        0,
        b""
    )
    .is_err());
    assert!(ks_roles_intern(
        &mut rows[..1024],
        &mut lengths[..1],
        &mut tags,
        &mut bits,
        0,
        &fields,
        b"x",
        0,
        b""
    )
    .is_err());
    let full = ks_roles_intern(
        &mut rows[..1024],
        &mut lengths,
        &mut tags,
        &mut bits,
        1024,
        &fields,
        b"x",
        0,
        b"",
    )
    .unwrap();
    assert_eq!(
        full,
        KsPackedColor {
            tag: 1,
            bits: 12 | (34 << 32)
        }
    );
    lengths[1023] = 1;
    let found = ks_roles_intern(
        &mut rows[..1024],
        &mut lengths,
        &mut tags,
        &mut bits,
        1024,
        &fields,
        b"x",
        1024,
        b"x",
    )
    .unwrap();
    assert_eq!(found, KsPackedColor { tag: 3, bits: 1023 });
    rows[1023].ios = 1;
    assert_eq!(ks_roles_reference_next(&rows, 0, false).unwrap(), u32::MAX);
    assert_eq!(
        ks_roles_reference_next(&rows[..1024], 44, false).unwrap(),
        1279
    );
    assert_eq!(
        ks_roles_reference_next(&rows[..1024], 1280, false).unwrap(),
        u32::MAX
    );
    assert_eq!(
        ks_roles_reference_next(&rows[..1024], 1279, false).unwrap(),
        1279
    );
}
