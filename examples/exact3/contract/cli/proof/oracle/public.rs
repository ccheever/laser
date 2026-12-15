// Compare the whole source/path API after driver admission, including errors.
use contract::lean::*;
use std::{fs, io::Write, path::Path};
fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for arg in std::env::args().skip(1) {
        let path = Path::new(&arg);
        let src = fs::read_to_string(path).unwrap();
        for result in [
            lean(&src, "app"),
            lean_plain(&src, "app"),
            lean_components(&src, "app"),
            lean_path(path, "app"),
            lean_path_plain(path, "app"),
            lean_components_path(path, "app"),
            shared_expressions(&src, None).map(|v| format!("{v:?}")),
            shared_expressions(&src, Some(path)).map(|v| format!("{v:?}")),
        ] {
            writeln!(out, "{result:?}").unwrap();
        }
    }

    // Missing file and parent, including a non-UTF-8 Unix path.
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let missing = Path::new(OsStr::from_bytes(b"no-such-proof-dir-\xff/absent.contract"));
    for result in [
        lean_path(missing, "app"),
        lean_path_plain(missing, "app"),
        lean_components_path(missing, "app"),
        shared_expressions("", Some(missing)).map(|v| format!("{v:?}")),
    ] {
        writeln!(out, "{result:?}").unwrap();
    }
}
