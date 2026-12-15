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

#[test]
fn cd_control_platform() {
    let web = exact_plan::page::Page::default().field("platform").unwrap();
    let schema = b"\x01\0\0\0\x02\x08\0\0\0platform\0\0\0\0";
    let mut dst = [0; 32];
    let n = k::cd_project_page(schema, b"web", b"", 0, &mut dst).unwrap();
    assert_eq!(Value::from_bytes(&dst[..n as usize]).unwrap(), Value::record(vec![web]));
    assert_eq!(k::cd_project_page(schema, b"", b"", 0, &mut dst).unwrap(), 0);
}

#[test]
fn cd_control_poll_retry() {
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let number = b.primitive(TypeKind::Number);
    let ty = b.record("Sample", &[("sequence", number)]);
    let (types, fields, names) = cd_tables(b.plan());
    let mut words = [10f64.to_bits(), 5f64.to_bits(), 12, 0, 0, 0];
    let start = words;
    let mut dst = [0; 14];
    for size in [13, 14] {
        let n = k::cd_poll_event(1, b"", 0, ty.0, &mut words, 5f64.to_bits(), 5f64.to_bits(), 5f64.to_bits(), false, &types, &fields, &names, &mut dst[..size]).unwrap();
        if size == 13 {
            assert_eq!(n, 4294967293);
            assert_eq!(words, start);
        } else {
            assert_eq!(n, 14);
            assert_eq!(words[2], 13);
            assert_eq!(Value::from_bytes(&dst).unwrap(), Value::record(vec![Value::Number(13.)]));
        }
    }
}
