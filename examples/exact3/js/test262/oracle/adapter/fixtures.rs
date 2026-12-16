pub fn fixtures(root: &Path, path: &str, text: &str) -> Vec<String> {
    use crate::ffi::*;
    let mut state = T262Row::default();
    let mut names = vec![];
    let mut ends = vec![];
    let mut stack = vec![];
    let mut sources = vec![];
    let mut item = Some((path.to_owned(), text.to_owned()));
    let mut found = vec![];
    while let Some((file, text)) = item {
        let dir = Path::new(&file).parent().unwrap_or(Path::new(""));
        let prefix = dir.to_string_lossy();
        let mut named = Vec::new();
        for e in std::fs::read_dir(root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if t262_neighbor(name.as_bytes(), text.as_bytes()).unwrap() {
                let mut dst = vec![0; prefix.len() + name.len() + 1];
                let len = t262_neighbor_path(prefix.as_bytes(), name.as_bytes(), &mut dst).unwrap();
                dst.truncate(len as usize);
                named.push(String::from_utf8(dst).unwrap());
            }
        }
        let mut named = ordered(named, 0, |s| (s, 0, ""));
        let mut p = 0;
        loop {
            let span = t262_specifier(text.as_bytes(), p).unwrap();
            if span == u64::MAX {
                break;
            }
            let end = span as u32;
            if let Some(f) = resolve(&file, &text[(span >> 32) as usize..end as usize]) {
                named.push(f);
            }
            if end as usize == text.len() {
                break;
            }
            p = end + 1;
        }
        for next in named {
            if !t262_fixture_name(
                path.as_bytes(),
                text.as_bytes(),
                next.as_bytes(),
                &names,
                &ends[..state.key.lo as usize],
            )
            .unwrap()
            {
                continue;
            }
            if let Ok(content) = std::fs::read_to_string(root.join(&next)) {
                loop {
                    match t262_enqueue(
                        next.as_bytes(),
                        &mut state,
                        &mut names,
                        &mut ends,
                        &mut stack,
                    )
                    .unwrap()
                    {
                        0 => break,
                        1 => {
                            let cap =
                                t262_capacity(ends.len().try_into().unwrap(), 1).unwrap() as usize;
                            assert!(cap > ends.len());
                            ends.resize(cap, 0);
                            stack.resize(cap, 0);
                        }
                        2 => {
                            let cap = t262_capacity(
                                names.len().try_into().unwrap(),
                                next.len().try_into().unwrap(),
                            )
                            .unwrap() as usize;
                            assert!(cap > names.len());
                            names.resize(cap, 0);
                        }
                        _ => unreachable!(),
                    }
                }
                found.push(next);
                sources.push(Some(content));
            }
        }
        let n = t262_pop(&mut state, &stack).unwrap();
        item = (n != u32::MAX).then(|| {
            (
                found[n as usize].clone(),
                sources[n as usize].take().unwrap(),
            )
        });
    }
    found
}
