fn scan_bytes(source: &[u8]) -> Option<Vec<u32>> {
    let mut rows = vec![0; 24];
    loop {
        let count = vfy::vfy_scan(source, &mut rows).unwrap();
        let words = usize::try_from(count).ok()? * 3;
        if words <= rows.len() {
            rows.truncate(words);
            return Some(rows);
        }
        rows.resize(words, 0);
    }
}

pub fn scan_rust_statics_in_source(rel_path: &str, source: &str) -> Vec<(String, usize, String)> {
    scan_bytes(source.as_bytes())
        .unwrap()
        .chunks_exact(3)
        .map(|row| {
            (
                rel_path.to_owned(),
                row[0] as usize,
                source[row[1] as usize..row[2] as usize].to_owned(),
            )
        })
        .collect()
}

pub fn verify_closed_statics_inventory(repo_root: &Path) -> Result<usize, Vec<String>> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    let mut names = Vec::new();
    let mut spans = Vec::new();
    let mut order = Vec::new();
    let mut errors = Vec::new();
    let mut job = [0u64; 6];
    let mut op = 0;
    let mut result = 0;
    loop {
        op = vfy::vfy_visit(&mut job, op, result).unwrap();
        result = 0;
        match op {
            1 => {
                let mut dst = [0; 64];
                let n = vfy::vfy_root(job[0] as u32, &mut dst).unwrap() as usize;
                if n != 0 {
                    dirs.push(repo_root.join(std::str::from_utf8(&dst[..n]).unwrap()));
                    result = 1;
                }
            }
            2 => {
                let dir = dirs.pop().unwrap();
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        let mut rel = path
                            .strip_prefix(repo_root)
                            .unwrap()
                            .to_string_lossy()
                            .as_bytes()
                            .to_vec();
                        let file = entry.file_name();
                        match vfy::vfy_entry(path.is_dir(), file.as_encoded_bytes(), &mut rel)
                            .unwrap()
                        {
                            0 => (),
                            1 => {
                                dirs.push(path);
                                result += 1;
                            }
                            2 => {
                                spans.push(u32::try_from(names.len()).unwrap());
                                names.extend(&rel);
                                spans.push(u32::try_from(names.len()).unwrap());
                                names.extend(path.as_os_str().as_encoded_bytes());
                                spans.push(u32::try_from(names.len()).unwrap());
                                files.push((path, rel));
                            }
                            _ => panic!("unknown directory operation"),
                        }
                    }
                }
            }
            3 => {
                order.resize(files.len(), 0);
                assert!(vfy::vfy_order(&names, &spans, &mut order).unwrap());
                result = order.len() as u64;
            }
            4 => {
                let (path, rel) = &files[order[job[3] as usize] as usize];
                let mut report = |line, name: &[u8]| {
                    let mut msg = vec![0; rel.len() + name.len() + 64];
                    let n = vfy::vfy_inventory(rel, line, name, &mut msg).unwrap();
                    if n != 0 {
                        msg.truncate(n as usize);
                        errors.push(String::from_utf8(msg).unwrap());
                    }
                };
                let bytes = std::fs::read(path).ok();
                match bytes.as_deref().and_then(scan_bytes) {
                    None => report(0, &[]),
                    Some(rows) => {
                        let source = bytes.unwrap();
                        for row in rows.chunks_exact(3) {
                            report(row[0], &source[row[1] as usize..row[2] as usize]);
                        }
                        result = (rows.len() / 3) as u64;
                    }
                }
                job[5] = errors.len() as u64;
            }
            5 => return Ok(job[4] as usize),
            6 => return Err(errors),
            _ => panic!("unknown inventory operation"),
        }
    }
}
