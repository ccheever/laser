pub(crate) fn scan_windows(source: &[u8], width: usize) -> Option<Vec<u64>> {
    let mut job = [0; 18];
    let mut rows = Vec::new();
    loop {
        let offset = job[0] as usize;
        let end = (offset + width).min(source.len());
        match vfy::vfy_scan_window(&mut job, &source[offset..end], end == source.len()).unwrap() {
            0 => return None,
            1 => (),
            2 => rows.extend_from_slice(&job[15..18]),
            3 => return Some(rows),
            _ => unreachable!(),
        }
    }
}

fn scan_bytes(source: &[u8]) -> Option<Vec<u64>> {
    if source.len() > u32::MAX as usize {
        return scan_windows(source, 1 << 20);
    }
    let mut rows = vec![0; 24];
    loop {
        let count = vfy::vfy_scan(source, &mut rows).unwrap();
        let words = usize::try_from(count).ok()? * 3;
        if words <= rows.len() {
            rows.truncate(words);
            return Some(rows.into_iter().map(u64::from).collect());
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
    inventory_pages(repo_root, u32::MAX as usize)
}

type Entry = (std::path::PathBuf, Vec<u8>);
fn external_order(files: &[Entry]) -> Vec<usize> {
    let mut stage: Vec<usize> = (0..files.len()).collect();
    let mut next = Vec::with_capacity(files.len());
    let mut j = [0; 5];
    let mut op = 0;
    loop {
        let (a, b, raw_a, raw_b): (&[u8], &[u8], &[u8], &[u8]) = if op == 1 {
            let (x, a) = &files[stage[j[2] as usize]];
            let (y, b) = &files[stage[j[3] as usize]];
            (
                a,
                b,
                x.as_os_str().as_encoded_bytes(),
                y.as_os_str().as_encoded_bytes(),
            )
        } else {
            (&[], &[], &[], &[])
        };
        op = vfy::vfy_merge_paths(&mut j, files.len() as u64, op, a, b, raw_a, raw_b).unwrap();
        match op {
            1 => (),
            2 => next.push(stage[j[4] as usize]),
            3 => {
                std::mem::swap(&mut stage, &mut next);
                next.clear()
            }
            4 => return stage,
            _ => unreachable!(),
        }
    }
}

fn inventory_pages(repo_root: &Path, limit: usize) -> Result<usize, Vec<String>> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    let mut size = 0usize;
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
                                size += rel.len() + path.as_os_str().as_encoded_bytes().len();
                                files.push((path, rel));
                            }
                            _ => panic!("unknown directory operation"),
                        }
                    }
                }
            }
            3 => {
                if size > limit || files.len() > limit / 3 {
                    order = external_order(&files);
                } else {
                    let mut names = Vec::with_capacity(size);
                    let mut spans = Vec::with_capacity(3 * files.len());
                    for (path, rel) in &files {
                        spans.push(names.len() as u32);
                        names.extend_from_slice(rel);
                        spans.push(names.len() as u32);
                        names.extend_from_slice(path.as_os_str().as_encoded_bytes());
                        spans.push(names.len() as u32);
                    }
                    let mut ids = vec![0; files.len()];
                    assert!(vfy::vfy_order(&names, &spans, &mut ids).unwrap());
                    order = ids.into_iter().map(|i| i as usize).collect();
                }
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
