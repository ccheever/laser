// Held values are immutable until K requests a different file.
// release::read and the archive group's Manifest interface are supplied
// by the pinned workspace until those groups provide their adapters.
fn cache_admit(root: &Path, hash: &str, target: &str) -> Result<Option<Complete>> {
    let mut j = [0; 9];
    let mut r = [0; 6];
    let mut action = 0;
    let mut held = String::new();
    let mut archive_bytes = 0;
    let mut expected = String::new();
    let mut name = "manifest.json".to_owned();
    let mut bytes = vec![];
    let mut stamped = BTreeMap::new();
    let mut manifest = None;
    let mut rows = None;
    let mut failure = None;
    let mut manifest_hash = None;
    loop {
        let op = crate::xtc::xtc_admit_step(
            action,
            hash.as_bytes(),
            held.as_bytes(),
            expected.as_bytes(),
            &bytes,
            &mut j,
            &r,
        )
        .unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [0; 6];
        r[0] = j[1];
        let result = (|| -> Result<()> {
            match op {
                1 => {
                    if let Some(marker) = cache_read_marker(root)? {
                        r[2] = 1;
                        held = marker.hash;
                        archive_bytes = marker.archive_bytes;
                        manifest_hash = marker.manifest_sha256;
                        r[3] = manifest_hash.is_some() as u64;
                        expected = manifest_hash.clone().unwrap_or_default();
                    }
                }
                2 => cache_walk(root, false, &mut stamped)?,
                3 | 7 => {
                    bytes = release::read(
                        &root.join(&name),
                        j[4],
                        &name,
                        "toolchain.manifest-mismatch",
                    )?
                }
                4 => {
                    let m =
                        serde_json::from_slice(&bytes).map_err(|e| unread(Path::new(&name), e))?;
                    crate::validate_manifest(&m, target)?;
                    manifest = Some(m);
                }
                5 => {
                    let m = manifest.take().unwrap();
                    stamped = cache_listed(std::mem::take(&mut stamped), &m)?;
                    r[4] = m.files.len() as u64;
                    rows = Some(m.files.into_iter().enumerate());
                }
                6 => {
                    let (index, (key, file)) = rows.as_mut().unwrap().next().unwrap();
                    assert_eq!(index as u64, j[3]);
                    name = key;
                    expected = file.sha256;
                    r[5] = file.bytes;
                }
                8 => release::observe("hash", "installed", j[5] as usize),
                _ => panic!("unexpected cache admission request {op}"),
            }
            Ok(())
        })();
        if let Err(e) = result {
            failure = Some(e);
            r[1] = 1;
        }
    }
    match (j[2], j[8]) {
        (0, 0) => Ok(None),
        (0, 1) => Ok(Some(Complete::verified(
            hash,
            archive_bytes,
            manifest_hash.unwrap(),
            stamped,
        ))),
        (1, _) => Err(failure.unwrap()),
        (2, _) => Err(difference(&name, "", 5)),
        _ => panic!("invalid admission result"),
    }
}
