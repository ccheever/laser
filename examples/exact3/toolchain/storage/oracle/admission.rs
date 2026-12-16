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
fn cache_fast_table(root: &Path, hash: &str) -> Result<bool> {
    let Some((meta, marker)) = marker_bytes(root)?.and_then(|bytes| marker_table(&bytes)) else {
        return Ok(false);
    };
    let mut walked = StampLoans::default();
    walk_table(root, false, &mut walked)?;
    let (a, actual) = pack_table(&walked);
    let (b, pinned) = pack_table(&marker);
    key_result(crate::xtc::xtc_cache_names(&a, &b).unwrap(), &a, &b)?;
    let held = &marker.0[meta[0] as usize..(meta[0]+meta[1]) as usize];
    Ok(crate::xtc::xtc_cache_fast(held, hash.as_bytes(), &pinned, &actual).unwrap())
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
    files: BTreeMap<String, Stamp>,
    manifest: &crate::Manifest,
) -> Result<BTreeMap<String, Stamp>> {
    let mut a = key_tape(&files);
    let b = key_tape(&manifest.files);
    let mut actual: Vec<_> = files
        .values()
        .flat_map(|s| [s.bytes, s.mode as u64])
        .collect();
    let wanted: Vec<_> = manifest
        .files
        .values()
        .flat_map(|s| [s.bytes, s.executable as u64])
        .collect();
    let mut meta = [0; 4];
    assert!(crate::xtc::xtc_cache_payload(&mut a, &mut actual, &mut meta).unwrap());
    a.truncate(meta[0] as usize);
    actual.truncate(meta[1] as usize);
    let tag = crate::xtc::xtc_cache_listed(
        meta[2] != 0,
        meta[3] as u32,
        cfg!(unix),
        manifest.target.as_bytes(),
        &a,
        &b,
        &actual,
        &wanted,
    )
    .unwrap();
    key_result(tag, &a, &b)?;
    Ok(files)
}
