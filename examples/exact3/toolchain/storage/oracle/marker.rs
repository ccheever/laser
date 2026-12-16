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
    encode_table(value.hash.as_bytes(), value.manifest_sha256.as_deref(), value.archive_bytes, &names, &rows)
}

fn encode_table(hash: &[u8], digest: Option<&str>, archive: u64, names: &[u8], rows: &[u64]) -> Vec<u8> {
    let manifest = digest.unwrap_or_default().as_bytes();
    let mut bytes =
        vec![0; crate::xtc::xtc_marker_bound(hash, manifest, names, rows).unwrap().min(u32::MAX as u64) as usize];
    let n = crate::xtc::xtc_marker_encode(
        hash,
        manifest,
        names,
        digest.is_some(),
        archive,
        rows,
        &mut bytes,
    )
    .unwrap();
    assert_ne!(n, 0);
    bytes.truncate(n as usize);
    bytes
}
// The K index owns row selection and order. The host lends raw capacity.
type StampLoans = (Vec<u8>, Vec<u64>, Vec<u32>);
fn pack_table((keys, rows, order): &StampLoans) -> (Vec<u8>, Vec<u64>) {
    let mut names = vec![0; (keys.len() + 4 * order.len()).min(u32::MAX as usize)];
    let mut stamps = vec![0; 8 * order.len()];
    let n = crate::xtc::xtc_cache_pack(keys, rows, order, &mut names, &mut stamps).unwrap();
    assert_ne!(n, u64::MAX);
    names.truncate(n as usize);
    (names, stamps)
}
fn marker_table(source: &[u8]) -> Option<([u64; 8], StampLoans)> {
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
    order.truncate(meta[7] as usize);
    Some((meta, (buf, rows, order)))
}
fn marker_decode(source: &[u8]) -> Option<Complete> {
    let (meta, (buf, rows, order)) = marker_table(source)?;
    let string = |p: u64, n: u64| {
        std::str::from_utf8(&buf[p as usize..(p + n) as usize])
            .unwrap()
            .to_owned()
    };
    let mut files = BTreeMap::new();
    for &idx in &order[..meta[7] as usize] {
        let v = &rows[idx as usize * 10..][..10];
        let key = string(v[0], v[1]);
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
