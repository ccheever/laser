use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

fn resolve(
    input: &str,
    s: &[u64],
    cwd: &OsStr,
    home: Option<&OsStr>,
    cache: Option<&OsStr>,
    deny: Option<&OsStr>,
) -> (PathBuf, PathBuf, Option<PathBuf>, String) {
    let mut dst = vec![0; 256];
    let mut spans = [0; 4];
    loop {
        let n = k::lo_cli_paths(
            input.as_bytes(),
            s,
            cwd.as_bytes(),
            home.unwrap_or_default().as_bytes(),
            cache.unwrap_or_default().as_bytes(),
            deny.unwrap_or_default().as_bytes(),
            u32::from(home.is_some())
                | u32::from(cache.is_some()) << 1
                | u32::from(deny.is_some()) << 2,
            &mut dst,
            &mut spans,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        if n as usize <= dst.len() {
            break;
        }
        dst.resize(n as usize, 0);
    }
    let get = |v: u64| &dst[(v >> 32) as usize..][..v as u32 as usize];
    let path = |v| PathBuf::from(OsStr::from_bytes(get(v)));
    (
        path(spans[0]),
        path(spans[1]),
        (spans[2] != u64::MAX).then(|| path(spans[2])),
        std::str::from_utf8(get(spans[3])).unwrap().to_owned(),
    )
}
