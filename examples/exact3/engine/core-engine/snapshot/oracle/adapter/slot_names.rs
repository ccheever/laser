// Slot names from the runtime plan, authored plan and overrides may
// belong to different string pools. K assigns their shared identities.
fn snapshot_symbols<'a>(names: impl Iterator<Item = &'a str>) -> Vec<u32> {
    let mut bytes = Vec::new();
    let mut fields = Vec::new();
    for name in names {
        fields.push(bytes.len() as u32);
        bytes.extend_from_slice(name.as_bytes());
        fields.push(bytes.len() as u32);
    }
    let mut keys = vec![0; fields.len() / 2];
    let mut table = vec![0; fields.len() + 1];
    assert_eq!(
        snapshot_abi::code::ce_snapshot_intern(&fields, &bytes, &mut table, &mut keys).unwrap(),
        0
    );
    keys
}
