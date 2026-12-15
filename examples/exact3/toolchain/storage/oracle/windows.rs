// The unchanged NT visitor is supplied raw directory observations. No
// Windows kernel or handle behavior is inferred from this comparison.
use super::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io as stdio};
struct Directory {
    name: String,
    write: i64,
    change: i64,
}
struct Kind {
    directory: bool,
    regular: bool,
    identity: (u64, u64),
    len: u64,
}
impl Directory {
    fn names(&self) -> stdio::Result<Vec<String>> {
        Ok(vec![self.name.clone()])
    }
    fn child(&self, _: &str, _: bool) -> stdio::Result<Self> {
        unreachable!()
    }
    fn kind_with_times(&self, _: &str) -> stdio::Result<(Kind, i64, i64)> {
        Ok((
            Kind {
                directory: false,
                regular: true,
                identity: (9, 13),
                len: 19,
            },
            self.write,
            self.change,
        ))
    }
}
include!("win_reference.rs");

pub fn emit() {
    for error in [
        stdio::Error::other("synthetic"),
        stdio::Error::from(stdio::ErrorKind::NotADirectory),
        stdio::Error::from_raw_os_error(2),
        stdio::Error::from_raw_os_error(13),
        stdio::Error::from_raw_os_error(rustix::io::Errno::NOTDIR.raw_os_error()),
    ] {
        let raw = error.raw_os_error().is_some();
        let bad = error.kind() == stdio::ErrorKind::NotADirectory;
        let message = error.to_string();
        let result = open_error(error, "unavailable", "invalid");
        let invalid = xtc::xtc_win_open_invalid(raw, bad).unwrap();
        assert_eq!(result.code, if invalid { "invalid" } else { "unavailable" });
        assert_eq!(result.reason, message);
        assert_eq!(result.remedy, None);
        println!(
            "{}",
            json!(["win_error", raw, bad, result.code, result.reason])
        );
    }
    for name in [
        "a",
        "x.exe",
        "x.ExE",
        "x.EXE",
        "x.exe.",
        ".exe",
        "..exe",
        "x.exes",
        "a.b.exe",
        "λ.eXe",
        "x.exe ",
        ".EXE",
        "x.EXé",
        "no_extension",
    ] {
        for (write, change) in [
            (0, -1),
            (-10000001, 10000001),
            (116444736000000000, 133000000000000000),
            (i64::MIN, i64::MAX),
        ] {
            let dir = Directory {
                name: name.into(),
                write,
                change,
            };
            let mut files = BTreeMap::new();
            visit(&dir, "", &mut files).unwrap();
            let s = &files[name];
            let row = [
                s.bytes,
                s.mode as u64,
                s.modified.0 as u64,
                s.modified.1 as u64,
                s.changed.0 as u64,
                s.changed.1 as u64,
                s.device,
                s.inode,
            ];
            let mut dst = [0; 8];
            assert!(
                xtc::xtc_win_stamp(name.as_bytes(), 19, 9, 13, write, change, &mut dst).unwrap()
            );
            assert_eq!(row, dst, "{name} {write} {change}");
            println!(
                "{}",
                json!([
                    "win_stamp",
                    name,
                    write.to_le_bytes(),
                    change.to_le_bytes(),
                    row
                ])
            );
        }
    }
}
