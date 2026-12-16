fn main() {
    let stage = |id, order: usize, holds: usize| {
        ks_roles_set(
            &[id],
            &[2],
            &[1],
            1,
            &mut [0],
            &mut [0][..order],
            &mut [0],
            &mut [0],
            &mut [0],
            &mut [0][..holds],
        )
        .unwrap()
    };
    assert_eq!(stage(0, 1, 1).first, 0);
    assert_eq!(stage(1, 1, 1).count, 0);
    assert_eq!(stage(256, 1, 1).first, u32::MAX);
    assert_eq!(stage(0, 0, 1).first, u32::MAX);
    assert_eq!(stage(0, 1, 0).first, u32::MAX);
    let differs = ks_style_roles_session_set_overrides;
    assert!(!differs(&[], &[], &[], &[1], &[0], &[10]).unwrap());
    assert!(differs(&[1], &[0], &[10], &[], &[], &[]).unwrap());
    assert!(!differs(&[1], &[0], &[10], &[1], &[0], &[10]).unwrap());
    assert!(differs(&[1], &[0], &[10], &[2], &[0], &[10]).unwrap());
    assert!(differs(&[1], &[1], &[10], &[1], &[0], &[10]).unwrap());
    assert!(differs(&[1], &[0], &[10], &[1], &[0], &[11]).unwrap());
    assert!(!differs(&[1], &[], &[10], &[2], &[0], &[10]).unwrap());
    assert!(!differs(&[1], &[0], &[10], &[2], &[], &[10]).unwrap());
    assert!(!differs(&[1], &[0], &[], &[2], &[0], &[10]).unwrap());
    assert!(!differs(&[1], &[0], &[10], &[2], &[0], &[]).unwrap());
    assert_eq!(
        ks_style_roles_session_install(&[1], &[1], 1, false, &mut []).unwrap(),
        u32::MAX
    );
    assert_eq!(ks_style_roles_session_bound(&[0, 1, 0], false).unwrap(), 2);
    let flags = ks_role_site_flags;
    let sites = [(1 << 32) | 3];
    assert_eq!(flags(&sites, b"a", b"a", 3, true, false).unwrap(), 4);
    assert_eq!(flags(&sites, b"a", b"b", 3, true, false).unwrap(), 5);
    assert_eq!(flags(&sites, b"a", b"a", 4, true, false).unwrap(), 5);
    assert_eq!(flags(&sites, b"a", b"b", 3, false, false).unwrap(), 4);
    assert_eq!(flags(&sites, b"a", b"\xff", 3, true, false).unwrap(), 0);
    assert_eq!(
        flags(
            &[(4 << 32) | 3, (3 << 32) | 4],
            b"abc",
            b"d",
            7,
            true,
            false
        )
        .unwrap(),
        0
    );
}
