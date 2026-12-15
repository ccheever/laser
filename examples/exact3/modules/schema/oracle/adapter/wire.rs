pub fn frame(dst: &mut Vec<u8>, data: impl AsRef<[u8]>) {
    let s = data.as_ref();
    dst.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend_from_slice(s);
}

pub fn manifest<'a>(
    base: &str,
    contributions: impl IntoIterator<Item = &'a crate::BundleContribution>,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    frame(&mut bytes, base);
    for c in contributions {
        match c {
            crate::BundleContribution::AndroidPermission { name } => {
                bytes.push(1);
                frame(&mut bytes, name);
            }
            crate::BundleContribution::AndroidManifestFragment { path, xml } => {
                bytes.push(2);
                frame(&mut bytes, path);
                frame(&mut bytes, xml);
            }
            _ => bytes.push(0),
        }
    }
    bytes
}
