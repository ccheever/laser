fn atom_scopes(scopes: &std::collections::BTreeMap<u32, Vec<(String, String)>>) -> Vec<u8> {
    let mut dst = vec![];
    for (id, entries) in scopes {
        dst.extend(id.to_le_bytes());
        let mark = dst.len();
        dst.extend(0u32.to_le_bytes());
        for (alias, target) in entries {
            for field in [alias, target] {
                dst.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
                dst.extend(field.as_bytes());
            }
        }
        let bytes = u32::try_from(dst.len() - mark - 4).unwrap();
        dst[mark..mark + 4].copy_from_slice(&bytes.to_le_bytes());
    }
    dst
}
