// Diagnostic controls only. These wrappers are linked by the partial
// overlay but its unmodified suites and public examples do not reach them.
#[test]
fn cd_control_unused_entries() {
    let mut seal = [0; 32];
    assert!(k::cd_account_seal(123, u64::MAX, &mut seal).unwrap());
    assert_eq!(&seal[..], format!("{:016x}{:016x}", 123, u64::MAX).as_bytes());
    assert!(k::cd_account_cache(true, b"exactAccount").unwrap());
    assert!(k::cd_fetch_uses_secret(b"test {secret:name}").unwrap());
    assert_eq!(k::cd_work_kind(true, true, false, 1, 1).unwrap(), 2);
    assert_eq!(k::cd_work_kind(true, true, false, 2, 1).unwrap(), 0);
    assert!(!k::cd_conclude(true, 4, 5).unwrap());
    assert!(k::cd_within_steps(2, 65532).unwrap());
    assert!(!k::cd_within_steps(2, 65533).unwrap());
    assert_eq!(k::cd_cell(10, 2, 0, 1, ResourcePart::HasMore as u32).unwrap(), (18 + PAGE_CELLS) as u64);
    assert_eq!(k::cd_landing(&[8, 1, 0, 0, 0, 40], &[], &[], &[], &[], &[], &[]).unwrap(), (1 << 32) | u64::from(u32::MAX));
}
