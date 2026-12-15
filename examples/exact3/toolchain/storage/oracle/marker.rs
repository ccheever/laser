// Included in the reference harness and in the disposable cache module.
// All serialization, parsing, map ordering and duplicate decisions run
// in K. Rust lends bytes, carries an ordered map and restores public types.
fn marker_encode(value: &Complete) -> Vec<u8> {
    let mut names = Vec::new();
    let mut rows = Vec::new();
    for (key, stamp) in &value.files {
        names.extend_from_slice(&u32::try_from(key.len()).unwrap().to_le_bytes());
        names.extend_from_slice(key.as_bytes());
        rows.extend([
            stamp.bytes,
            stamp.mode as u64,
            stamp.modified.0 as u64,
            stamp.modified.1 as u64,
            stamp.changed.0 as u64,
            stamp.changed.1 as u64,
            stamp.device,
            stamp.inode,
        ]);
    }
    let hash = value.hash.as_bytes();
    let manifest = value
        .manifest_sha256
        .as_deref()
        .unwrap_or_default()
        .as_bytes();
    let mut bytes =
        vec![0; crate::xtc::xtc_marker_bound(hash, manifest, &names, &rows).unwrap() as usize];
    let n = crate::xtc::xtc_marker_encode(
        hash,
        manifest,
        &names,
        value.manifest_sha256.is_some(),
        value.archive_bytes,
        &rows,
        &mut bytes,
    )
    .unwrap();
    assert_ne!(n, 0);
    bytes.truncate(n as usize);
    bytes
}
fn marker_decode(source: &[u8]) -> Option<Complete> {
    let slots =
        crate::xtc::xtc_marker_slots(u32::try_from(source.len()).unwrap()).unwrap() as usize;
    let mut rows = vec![0; slots * 10];
    let mut order = vec![0; slots];
    let mut scratch = vec![0; source.len()];
    let mut buf = vec![0; source.len()];
    let mut meta = [0; 8];
    if !crate::xtc::xtc_marker_decode(
        source,
        &mut scratch,
        &mut buf,
        &mut meta,
        &mut rows,
        &mut order,
    )
    .unwrap()
    {
        return None;
    }
    let string = |p: u64, n: u64| {
        std::str::from_utf8(&buf[p as usize..(p + n) as usize])
            .unwrap()
            .to_owned()
    };
    let mut files = BTreeMap::new();
    for &idx in &order[..meta[7] as usize] {
        let v = &rows[idx as usize * 10..][..10];
        let key = string(v[0], v[1]);
        if let Some(last) = files.keys().next_back() {
            assert!(last < &key)
        }
        let stamp = Stamp {
            bytes: v[2],
            mode: u32::try_from(v[3]).unwrap(),
            modified: (v[4] as i64, v[5] as i64),
            changed: (v[6] as i64, v[7] as i64),
            device: v[8],
            inode: v[9],
        };
        files.insert(key, stamp);
    }
    Some(Complete {
        hash: string(meta[0], meta[1]),
        archive_bytes: meta[2],
        files,
        manifest_sha256: (meta[5] != 0).then(|| string(meta[3], meta[4])),
    })
}
fn cache_digest(data: &[u8]) -> String {
    let mut dst = [0; 64];
    assert!(crate::xtc::xtc_cache_digest(data, &mut dst).unwrap());
    String::from_utf8(dst.to_vec()).unwrap()
}
