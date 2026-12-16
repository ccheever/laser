include!("files_ref.rs");
pub fn exercise(i: u32, word: &str, reply: &str) {
    use super::file_k::*;
    let mut store = DeclarationFiles::default();
    let mut rows = [u32::MAX; 40];
    let mut data = [0; 1024];
    assert_eq!(cli_capture_begin(&mut rows).unwrap(), 0);
    // Canonical key bytes can contain a platform filename that is not UTF-8.
    let mut key = format!("/x/{}_{}", i, word.replace('/', "_")).into_bytes();
    if i % 16 == 0 {
        key.push(255);
    }
    #[cfg(unix)]
    let path = {
        use std::os::unix::ffi::OsStrExt;
        Path::new(std::ffi::OsStr::from_bytes(&key))
    };
    #[cfg(not(unix))]
    let path = Path::new(std::str::from_utf8(&key).unwrap());
    let attempts = |rows: &[u32]| u64::from(rows[2]) | (u64::from(rows[5]) << 32);
    let mut count = 0;
    for call in 0..2 {
        let ok = call == 1 || i % 3 != 0;
        let text = if call == 0 { reply } else { "updated" };
        let expected = store.capture(path, || {
            count += 1;
            if ok {
                Ok(text.to_owned())
            } else {
                Err(std::io::ErrorKind::NotFound.into())
            }
        });
        let mut status = if call == 0 {
            cli_capture_read(&key, &mut rows, &mut data).unwrap()
        } else {
            assert_eq!(cli_capture_read_at(&mut rows).unwrap(), 4);
            cli_capture_canonical(b"/x", &key, true, &mut rows, &mut data).unwrap()
        };
        if status == 4 {
            status =
                cli_capture_complete(attempts(&rows), ok, text.as_bytes(), &mut rows, &mut data)
                    .unwrap();
        }
        assert_eq!(attempts(&rows), count, "attempts {i} {path:?}");
        match expected {
            Err(_) => assert_eq!(status, 1, "failure {i} {path:?}"),
            Ok(v) => {
                assert_eq!(status, 0, "capture {i} {path:?}");
                assert_eq!(rows[4], 0);
                let from = rows[8] as usize;
                assert_eq!(
                    &data[from..from + rows[9] as usize],
                    v.as_bytes(),
                    "value {i} {path:?}"
                );
            }
        }
    }
    assert_eq!(cli_capture_read_at(&mut rows).unwrap(), 4);
    let status = cli_capture_canonical(b"/y", &key, true, &mut rows, &mut data).unwrap();
    assert_eq!(status, 8, "outside {i} {path:?}");
    // Put adjacent keys on both sides of the original. Use Path's
    // own equality for current-directory and separator aliases.
    let prefix = format!(
        "{}{}",
        if i % 2 == 0 { "a" } else { "z" },
        word.replace('/', "_")
    );
    let spelling = format!("/x/{prefix}/tag");
    let alias = format!("/x//{prefix}/./tag/");
    for name in [&*spelling, "/a", "/z", &*alias, "/a/.", "/z/"] {
        let path = Path::new(name);
        let expected = store
            .capture(path, || {
                count += 1;
                Ok(name.to_owned())
            })
            .unwrap();
        let mut status = cli_capture_read(name.as_bytes(), &mut rows, &mut data).unwrap();
        if status == 4 {
            status =
                cli_capture_complete(attempts(&rows), true, name.as_bytes(), &mut rows, &mut data)
                    .unwrap();
        }
        assert_eq!((status, attempts(&rows)), (0, count), "index {i} {name:?}");
        let at = 6 + 4 * rows[4] as usize;
        let begin = rows[at + 2] as usize;
        assert_eq!(
            &data[begin..begin + rows[at + 3] as usize],
            expected.as_bytes(),
            "lease {i} {name:?}"
        );
    }
    static REFUSAL: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let why = REFUSAL.get_or_init(|| {
        DeclarationFiles::default()
            .read_at(Path::new("/not-the-root"), Path::new("."))
            .unwrap_err()
            .to_string()
    });
    let n = (i % 129) as usize;
    let used = cli_capture_refusal(&mut data[..n]).unwrap();
    if n < why.len() {
        assert_eq!(used, -1);
    } else {
        assert_eq!(used, why.len() as i64);
        assert_eq!(&data[..why.len()], why.as_bytes());
    }
}
