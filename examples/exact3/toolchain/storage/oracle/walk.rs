// Inserted into cache.rs only in the test overlay. Iterators, system
// errors and PathBuf values remain opaque to K. The iterator requested
// by job depth is always the last live one.
fn cache_walk(root: &Path, sweep: bool, files: &mut BTreeMap<String, Stamp>) -> Result<()> {
    let mut storage = StampLoans::default();
    let result = walk_table(root, sweep, &mut storage);
    let (keys, rows, order) = storage;
    for &slot in &order {
        let row = &rows[slot as usize * 10..][..10];
        let name = &keys[row[0] as usize..(row[0]+row[1]) as usize];
        files.insert(String::from_utf8(name.to_vec()).unwrap(), Stamp {
            bytes: row[2], mode: row[3] as u32,
            modified: (row[4] as i64, row[5] as i64),
            changed: (row[6] as i64, row[7] as i64),
            device: row[8], inode: row[9],
        });
    }
    result
}

fn walk_table(root: &Path, sweep: bool, storage: &mut StampLoans) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let mut directories: Vec<(std::path::PathBuf, fs::ReadDir)> = Vec::new();
    let mut current = root.to_owned();
    let mut relative = vec![];
    let mut keys = Vec::new();
    let mut rows = Vec::new();
    let mut order = Vec::new();
    let mut j = [0; 16];
    let mut r = [0; 11];
    let mut action = 0;
    let mut error = None;
    loop {
        let op = crate::xtc::xtc_cache_walk(action, sweep, &relative, &mut j, &r, &mut keys, &mut rows, &mut order).unwrap();
        assert_eq!(j[2] as usize, directories.len());
        if op == 0 {
            break;
        }
        action = 1;
        r = [0; 11];
        r[0] = j[1];
        let status = (|| -> std::io::Result<()> {
            match op {
                1 => directories.push((current.clone(), fs::read_dir(&current)?)),
                2 => {
                    let (parent, iter) = directories.last_mut().unwrap();
                    current = parent.clone();
                    if let Some(entry) = iter.next().transpose()? {
                        current = entry.path();
                        relative.clear();
                        relative.extend_from_slice(
                            current.strip_prefix(root).unwrap().as_os_str().as_bytes(),
                        );
                        r[2] = 1;
                    }
                }
                3 => {
                    let m = fs::symlink_metadata(&current)?;
                    r[3..].copy_from_slice(&[
                        m.len(),
                        m.mode() as u64,
                        m.mtime() as u64,
                        m.mtime_nsec() as u64,
                        m.ctime() as u64,
                        m.ctime_nsec() as u64,
                        m.dev(),
                        m.ino(),
                    ]);
                }
                4 => {
                    keys.resize(keys.len() + relative.len(), 0);
                    rows.resize(rows.len() + 10, 0);
                    order.push(0);
                }
                5 => drop(directories.pop().unwrap()),
                6 => match fs::symlink_metadata(&current)?.modified()?.elapsed() {
                    Ok(t) => r[2] = t.as_secs(),
                    Err(_) => r[1] = 1,
                },
                7 => fs::remove_dir_all(&current)?,
                _ => panic!("unknown walk request {op}"),
            }
            Ok(())
        })();
        if let Err(e) = status {
            r[1] = e.raw_os_error().unwrap_or(-1) as u64;
            error = Some(e);
        }
    }
    assert!(directories.is_empty());
    order.truncate(j[7] as usize);
    *storage = (keys, rows, order);
    match j[3] {
        0 => Ok(()),
        1 if sweep => Err(io(error.unwrap())),
        1 => Err(unread(&current, error.unwrap())),
        2 => Err(io("non-UTF-8 cache path")),
        3 => Err(differs(
            std::str::from_utf8(&relative).unwrap(),
            "is a link or special file",
        )),
        _ => unreachable!(),
    }
}

fn cache_read_marker(root: &Path) -> Result<Option<Complete>> {
    Ok(marker_bytes(root)?.and_then(|bytes| marker_decode(&bytes)))
}

fn marker_bytes(root: &Path) -> Result<Option<Vec<u8>>> {
    let mut j = [0; 3];
    let mut r = [0; 4];
    let mut action = 0;
    let file = root.join(".complete.json");
    let mut bytes = vec![];
    loop {
        let op = crate::xtc::xtc_marker_read(action, &mut j, &r).unwrap();
        if op == 0 {
            break;
        }
        r = [j[1], 0, 0, 0];
        action = 1;
        let status = (|| -> std::io::Result<()> {
            match op {
                1 | 2 => {
                    let m = fs::symlink_metadata(if op == 1 { root } else { &file })?;
                    r[2] = m.mode() as u64;
                    r[3] = m.len();
                }
                3 => bytes = fs::read(&file)?,
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = status {
            r[1] = e.raw_os_error().unwrap_or(-1) as u64;
        }
    }
    match j[2] {
        0 => Ok(Some(bytes)),
        1 => Err(refuse("toolchain.incomplete-cache", ENTRY)),
        2 => Err(refuse(
            "toolchain.incomplete-cache",
            ".complete.json is not a regular file that can be read",
        )),
        _ => unreachable!(),
    }
}
