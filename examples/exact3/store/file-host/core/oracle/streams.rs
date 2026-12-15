// Exercise the actual adapter through real handles, comparing all bytes and
// error kinds. The focused K replay supplies short reads and interruptions.
use std::{fs, path::Path};

mod reader {
    use std::{cell::RefCell, fs::File, io, path::Path};
    #[derive(Debug, PartialEq)]
    pub(super) enum Op {
        Open,
        Length,
        Read(usize),
    }
    thread_local! {
        static LOG: RefCell<Vec<Op>> = const { RefCell::new(Vec::new()) };
    }
    fn tally(_: &Path, op: Op) {
        LOG.with(|log| log.borrow_mut().push(op))
    }
    pub(super) fn work() -> Vec<Op> {
        LOG.with(|log| log.take())
    }
    include!("adapter/read.rs");
}

fn compare(path: &Path) {
    let expected = fs::read(path).map_err(|e| (e.kind(), e.raw_os_error()));
    let actual = reader::read_whole(path).map_err(|e| (e.kind(), e.raw_os_error()));
    assert_eq!(actual, expected, "{}", path.display());
    use reader::Op::*;
    assert_eq!(
        reader::work(),
        [Open, Length, Read(expected.map_or(0, |b| b.len()))]
    );
}

fn main() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    let dir = std::env::temp_dir().join(format!("read-streams-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut n = 0;
    let mut rejected = 0;
    let names = [b"m1".as_slice(), b"m1\xff"];
    let sizes = [
        0, 1, 15, 16, 17, 4095, 4096, 4097, 8191, 8192, 8193, 16384, 65535, 1048583,
    ];
    let mut expected = names.len() * (4 + 2 * sizes.len());
    for name in names {
        let file = dir.join(OsStr::from_bytes(name));
        let link = dir.join("link");
        symlink(&file, &link).unwrap();
        for path in [&file, &dir, &link] {
            compare(path);
            n += 1;
        }
        for size in sizes {
            let bytes: Vec<u8> = (0..size).map(|i| (i * 37 + i / 4096) as u8).collect();
            if let Err(e) = fs::write(&file, bytes) {
                assert_eq!(name, b"m1\xff");
                assert_eq!(size, 0);
                assert_eq!(e.raw_os_error(), Some(92));
                // The failed create need not have the same errno as a later open.
                assert!(fs::read(&file).is_err());
                compare(&file);
                compare(&link);
                n += 2;
                fs::remove_file(&link).unwrap();
                expected -= 1 + 2 * (sizes.len() - 1);
                rejected = e.raw_os_error().unwrap();
                break;
            }
            compare(&file);
            compare(&link);
            n += 2;
        }
        if rejected != 0 {
            continue;
        }
        compare(&file.join("child"));
        n += 1;
        fs::remove_file(&file).unwrap();
        fs::remove_file(&link).unwrap();
    }
    fs::remove_dir(&dir).unwrap();
    reader::random_bits().unwrap();
    let events = reader::work();
    assert_eq!(events, [reader::Op::Open, reader::Op::Read(16)]);
    let identities = events
        .iter()
        .filter(|e| matches!(e, reader::Op::Read(16)))
        .count();
    assert_eq!(n, expected);
    println!("reads {n} identity {identities} raw_errno {rejected} expected {expected}");
}
