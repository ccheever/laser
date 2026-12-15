// The caller lends the ordered Rust input until the last requested
// installation. Publication is possible only on K's marker-write request.
fn cache_write_tree(root: &Path, hash: &str, archive_bytes: u64, files: Files) -> Result<()> {
    let mut action = 0;
    let mut job = [0; 6];
    let mut reply = [0; 2];
    let count = files.len() as u64;
    let mut entries = files.iter().enumerate();
    let mut digest = String::new();
    let mut stamped = BTreeMap::new();
    let mut encoded = Vec::new();
    let mut failure = None;
    loop {
        let op = crate::xtc::xtc_cache_tree(action, count, &mut job, &reply).unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        reply = [job[1], 0];
        let result = (|| -> Result<()> {
            match op {
                1 => digest = cache_digest(&files["manifest.json"].0),
                2 => {
                    let (idx, (name, (data, executable))) = entries.next().unwrap();
                    assert_eq!(idx as u64, job[3]);
                    crate::xtc_storage::install(
                        4,
                        &root.join(name),
                        root,
                        "",
                        data,
                        false,
                        false,
                        *executable,
                    )?;
                }
                3 => cache_walk(root, false, &mut stamped)?,
                4 => {
                    let marker = Complete::verified(
                        hash,
                        archive_bytes,
                        std::mem::take(&mut digest),
                        std::mem::take(&mut stamped),
                    );
                    encoded = marker_encode(&marker);
                }
                5 => {
                    crate::xtc_storage::install(
                        3,
                        &root.join(".complete.json"),
                        root,
                        "",
                        &encoded,
                        false,
                        false,
                        false,
                    )?;
                }
                _ => panic!("invalid write tree request {op}"),
            }
            Ok(())
        })();
        if let Err(err) = result {
            reply[1] = 1;
            failure = Some(err);
        }
    }
    match (job[2], job[5]) {
        (0, 1) => Ok(()),
        (1, 0) => Err(failure.unwrap()),
        _ => panic!("invalid write tree result"),
    }
}
