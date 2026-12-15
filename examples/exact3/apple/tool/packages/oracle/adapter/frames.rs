pub(super) fn field(dst: &mut Vec<u8>, v: &str) {
    dst.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
    dst.extend(v.as_bytes());
}
pub(super) fn routes(
    paths: &std::collections::BTreeMap<String, String>,
    callbacks: &std::collections::BTreeSet<String>,
) -> Vec<u8> {
    let mut data = u32::try_from(paths.len()).unwrap().to_le_bytes().to_vec();
    for (name, path) in paths {
        field(&mut data, name);
        field(&mut data, path);
    }
    for name in callbacks { field(&mut data, name); }
    data
}
pub(super) fn operations(entries: &[super::calls::Operation], commands: &str) -> Vec<u8> {
    let mut data=vec![];
    field(&mut data, commands);
    for e in entries {
        for v in [&e.key,&e.module,&e.name,&e.grants] { field(&mut data,v); }
    }
    data
}
