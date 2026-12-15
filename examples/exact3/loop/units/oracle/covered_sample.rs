fn lo_path_samples() -> Vec<(String, Option<PathBuf>, Option<PathBuf>, usize)> {
    use std::os::unix::ffi::OsStrExt;
    let mut cases = Vec::new();
    let raw = |s: &[u8]| PathBuf::from(std::ffi::OsStr::from_bytes(s));
    for word in [
        "",
        ".",
        "..",
        ".//.",
        "/abs",
        "//root/file",
        "a",
        "a/..",
        "a/../b",
        "/",
        "ab/./cd",
        "./a///.//b/",
        "a/.../b",
        ".a/.b",
        "a/..c",
        "a//..",
        "a\\..",
        "à/🎯",
        "p/q.js",
    ] {
        for failed in [0, 1, 2] {
            cases.push((
                word.into(),
                Some("/root".into()),
                Some("/root/d/file".into()),
                failed,
            ));
        }
    }
    for (root, file) in [
        (None, None),
        (Some("/root"), None),
        (Some("/root"), Some("/roo")),
        (Some("/root"), Some("/root")),
        (Some("/root"), Some("/rooted/a")),
        (Some("/root"), Some("/rootx")),
        (Some("/root"), Some("/xoot/a")),
        (Some("/root"), Some("/root/x")),
        (Some("/"), Some("/")),
        (Some("/"), Some("/λ")),
        (Some("/root/hi"), Some("/root/hi/x")),
    ] {
        cases.push((
            "dir/./file".into(),
            root.map(PathBuf::from),
            file.map(PathBuf::from),
            0,
        ));
    }
    cases.push(("leaf".into(), Some(raw(b"/a")), Some(raw(b"/a/\xff")), 0));
    cases.push((
        "leaf".into(),
        Some(raw(b"/\xff")),
        Some(raw(b"/\xff/leaf")),
        0,
    ));
    cases.push(("z".into(), Some("/x".into()), Some("/x".into()), 0));
    cases
}
