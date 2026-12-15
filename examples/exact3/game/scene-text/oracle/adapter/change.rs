fn change(kind: u32, path: &str, file: &str, text: &str, was: Option<&str>,
          span: (usize, usize), fields: &str, calls: &[u32]) -> String {
    let prior = was.unwrap_or_default();
    let mut dst = vec![0; 224 + fields.len() + 6 * (path.len()+file.len()+text.len()+prior.len())];
    let n = st_k::st_change(kind, path.as_bytes(), file.as_bytes(), text.as_bytes(),
        prior.as_bytes(), was.is_some(), span.0 as u64, span.1 as u64, fields.as_bytes(),
        if cfg!(debug_assertions) { calls } else { &[] }, &mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

fn edit(desc: &Desc, files: &[(String, String)], path: &str, value: &str) -> String {
    let path = match crate::canonical_path(path) {
        Ok(p) => p,
        Err(r) => return no(r.code(), &r.to_string(), &[]),
    };
    let mut calls = [0; 3];
    let mut last = 0;
    let mut same = false;
    let mut valid = false;
    let mut file = 0;
    let mut next = files.to_vec();
    let mut checked = None;
    let mut fields = String::new();
    loop {
        last = st_k::st_change_next(last, same, valid, &mut calls).unwrap();
        match last {
            1 => match crate::edit::splice(files, &path, value, Seeds::default()) {
                Err(r) => return no(r.code(), &r.to_string(), &r.refusals),
                Ok(r) => {
                    file = r.file;
                    next[file].1 = r.text;
                    same = crate::inspect::same(desc, files, &next);
                }
            },
            2 => {
                let verdict = check(desc, &next);
                valid = verdict.diagnostics.is_empty();
                checked = Some(verdict);
            }
            3 => match baked(desc, checked.as_ref().unwrap(), &next) {
                Ok(f) => fields = f,
                Err(e) => return no("bake", &e, &[]),
            },
            4 => return change(2, &path, "", "", None, (0,0), "", &calls),
            5 => return change(3, &path, &files[file].0, &next[file].1, None, (0,0), &fields, &calls),
            6 => return no("refused", "the rewritten texts do not check",
                           &checked.unwrap().diagnostics),
            _ => unreachable!(),
        }
    }
}
