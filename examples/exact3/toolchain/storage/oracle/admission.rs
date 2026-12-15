// Bridges a pair of ordered ABI maps to the K stamp comparison and
// manifest checks. The offset returned by K points at a length prefix.
fn key_tape<T>(files: &BTreeMap<String, T>) -> Vec<u8> {
    let mut v = vec![];
    for k in files.keys() {
        v.extend_from_slice(&u32::try_from(k.len()).unwrap().to_le_bytes());
        v.extend_from_slice(k.as_bytes());
    }
    v
}
fn stamp_words(files: &BTreeMap<String, Stamp>) -> Vec<u64> {
    files
        .values()
        .flat_map(|s| {
            [
                s.bytes,
                s.mode as u64,
                s.modified.0 as u64,
                s.modified.1 as u64,
                s.changed.0 as u64,
                s.changed.1 as u64,
                s.device,
                s.inode,
            ]
        })
        .collect()
}
fn difference(name: &str, extra: &str, tag: u32) -> crate::Refusal {
    let mut dst = vec![0; name.len() + extra.len() + 32];
    let n =
        crate::xtc::xtc_cache_difference(name.as_bytes(), extra.as_bytes(), tag, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    refuse(
        "toolchain.manifest-mismatch",
        String::from_utf8(dst).unwrap(),
    )
}
fn key_result(tag: u64, a: &[u8], b: &[u8]) -> Result<()> {
    let which = (tag >> 32) as u32;
    let buf = match which {
        0 => return Ok(()),
        1 | 3 | 4 => a,
        2 => b,
        5 => return Err(difference("manifest.json", "", 2)),
        6 => return Err(difference("manifest.json", "", 4)),
        _ => panic!("invalid key table"),
    };
    let p = tag as u32 as usize;
    let n = u32::from_le_bytes(buf[p..p + 4].try_into().unwrap()) as usize;
    Err(difference(
        std::str::from_utf8(&buf[p + 4..p + 4 + n]).unwrap(),
        "",
        which,
    ))
}
fn cache_listed(
    mut files: BTreeMap<String, Stamp>,
    manifest: &crate::Manifest,
) -> Result<BTreeMap<String, Stamp>> {
    let m = files.remove("manifest.json");
    let a = key_tape(&files);
    let b = key_tape(&manifest.files);
    let actual: Vec<_> = files
        .values()
        .flat_map(|s| [s.bytes, s.mode as u64])
        .collect();
    let wanted: Vec<_> = manifest
        .files
        .values()
        .flat_map(|s| [s.bytes, s.executable as u64])
        .collect();
    let tag = crate::xtc::xtc_cache_listed(
        m.is_some(),
        m.as_ref().map_or(0, |s| s.mode),
        cfg!(unix),
        manifest.target.as_bytes(),
        &a,
        &b,
        &actual,
        &wanted,
    )
    .unwrap();
    key_result(tag, &a, &b)?;
    files.insert("manifest.json".into(), m.unwrap());
    Ok(files)
}
