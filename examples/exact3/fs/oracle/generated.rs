// Seeded differential of the filesystem's text and byte interfaces.
// No generated path is used for a host file operation.
use exact_fs::{DocumentLease, FsError, FsRoots};
use std::io::{Seek, Write};
use std::sync::Arc;
include!(env!("FS_WINDOWS_MODULE"));
include!(env!("FS_PARSE_MODULE"));
#[path = "adapter/windows.rs"]
mod k;
use k::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
        choices[self.next() as usize % choices.len()]
    }
    fn part(&mut self) -> String {
        match self.next() % 64 {
            0 => "📸".repeat(127 + (self.next() % 2) as usize),
            1 => "é".repeat(254 + (self.next() % 3) as usize),
            2 => char::from_u32(self.next() % 256).unwrap().to_string(),
            3..=17 => self.next().to_string(),
            _ => self
                .pick(&[
                    "",
                    ".",
                    "..",
                    ".a",
                    "foo",
                    "a ",
                    "a.",
                    "con",
                    "cOn.txt",
                    "Lpt²",
                    "COM10",
                    "COM¹.png",
                    "NUL",
                    "a:b",
                    "Z",
                    "😀",
                    "写真",
                    "ß",
                    "\0",
                    "\t",
                    "\u{80}",
                    "\u{7f}",
                    "\n",
                    "x\r\ny",
                    "\"",
                    "\\",
                    "|",
                    "a?",
                    "data",
                ])
                .into(),
        }
    }
}

mod grammar;
fn main() {
    let seed = 0x9e3779b97f4a7c15;
    let mut rng = Rng(seed);
    let mut audit_rng = Rng(seed ^ 0x4653);
    grammar::growth();
    let mut done = 0usize;
    let roots = FsRoots {
        known_folder: Some(Arc::new(|role| {
            Ok(std::path::PathBuf::from("/base").join(role).into())
        })),
        ..Default::default()
    };
    let dir = Arc::new(std::fs::File::open(".").unwrap());
    let guard = Arc::new(());
    let mut file = tempfile::tempfile().unwrap();
    let mut dst = Vec::new();
    for i in 0..1_000_000 {
        let leaf = rng.part() + rng.pick(&["", "", "", ".txt", "/", " ", "\0"]);
        let mut tail = leaf.clone();
        let depth = if i % 16384 == 0 { 512 } else { rng.next() % 6 };
        for _ in 0..depth {
            tail.push_str(rng.pick(&["/", "/", "//", "\\"]));
            tail.push_str(&rng.part());
        }
        grammar::compare(i, &mut audit_rng, &tail);
        let win = rng
            .pick(&[
                "C:/",
                "c:\\",
                "\\\\?\\d:\\",
                "Q://",
                "z:/a/",
                "7:/",
                "",
                "C:",
            ])
            .to_owned()
            + &tail;
        let unix = rng.pick(&["/", "//", "/a/b/", ""]).to_owned() + &tail;
        let app = rng
            .pick(&[
                "app:/data/",
                "app://cache///",
                "app:/tmp/",
                "app:/",
                "other:/",
            ])
            .to_owned()
            + &tail;
        let known = rng
            .pick(&[
                "music:/",
                "videos:/",
                "desktop:/",
                "pictures:/",
                "screenshots:/",
                "downloads:/",
                "documents:/",
                "music:",
                "other:/",
            ])
            .to_owned()
            + &tail;
        dst.resize(tail.len() + 128, 0);
        let norm = rng.next() % 2 == 0;
        assert_eq!(
            k::validate_name(&leaf).map_err(|e| e.to_string()),
            reference::validate_name(&leaf).map_err(|e| e.to_string()),
            "leaf {i} {leaf:?}"
        );
        assert_eq!(
            k::NativePath::parse(&win, norm)
                .map(|p| p.grant_components())
                .map_err(|e| e.to_string()),
            reference::NativePath::parse(&win, norm)
                .map(|p| p.grant_components())
                .map_err(|e| e.to_string()),
            "drive {i} {win:?} {norm}"
        );
        let valid = format!(
            "{}:/a/{i}/文/{}",
            (b'a' + (rng.next() % 26) as u8) as char,
            rng.next()
        );
        assert_eq!(
            k::NativePath::parse(&valid, false)
                .unwrap()
                .grant_components(),
            reference::NativePath::parse(&valid, false)
                .unwrap()
                .grant_components(),
            "components {i} {valid:?}"
        );
        let (attributes, tag) = (rng.next(), rng.next());
        assert_eq!(
            k::known_entry(attributes, tag),
            reference::known_entry(attributes, tag),
            "known entry {i} {attributes} {tag}"
        );
        assert_eq!(
            k::open_known(1, attributes, tag, |_| Ok(2)).map_err(|e| e.to_string()),
            reference::open_known(1, attributes, tag, |_| Ok(2)).map_err(|e| e.to_string()),
            "tag {i} {attributes} {tag}"
        );

        let n = efs_normalize(unix.as_bytes(), &mut dst).unwrap();
        let normalized = match (n >> 32) as u32 {
            0 => Ok(std::path::PathBuf::from(
                std::str::from_utf8(&dst[..n as usize]).unwrap(),
            )),
            code @ (6 | 8) => {
                let size = efs_path_error(code, unix.as_bytes(), &mut dst).unwrap();
                let msg = String::from_utf8(dst[..size as usize].to_vec()).unwrap();
                Err(if code == 6 {
                    FsError::OutsideRoot(msg)
                } else {
                    FsError::InvalidArgument(msg)
                })
            }
            code => panic!("normalize {i} {unix:?} code {code}"),
        };
        assert_eq!(
            normalized,
            exact_fs::normalize(&unix),
            "normalize {i} {unix:?}"
        );
        assert_eq!(
            efs_known(known.as_bytes()).unwrap() != 0,
            exact_fs::is_known_folder(&known),
            "known {i} {known:?}"
        );
        let n = efs_resolve(known.as_bytes(), &mut dst).unwrap();
        match roots.resolve_known_folder(&known) {
            Ok(path) => {
                assert_eq!(n >> 56, 0, "resolve {i} {known:?}");
                let role = &known[..(n >> 32) as usize];
                let suffix = std::str::from_utf8(&dst[..n as u32 as usize]).unwrap();
                assert_eq!(
                    path,
                    std::path::Path::new("/base").join(role).join(suffix),
                    "resolve {i} {known:?}"
                );
            }
            Err(FsError::OutsideRoot(_)) => assert_eq!(n >> 56, 6, "resolve {i} {known:?}"),
            Err(FsError::InvalidArgument(_)) => assert_eq!(n >> 56, 8, "resolve {i} {known:?}"),
            Err(e) => panic!("{known:?} {e}"),
        }
        let slot = efs_app_root(app.as_bytes(), false).unwrap();
        match stock::App.parse(&app) {
            Ok((index, parts)) => {
                assert_eq!(slot, index as u32 + 1, "app {i} {app:?}");
                let start = app[5..]
                    .trim_start_matches('/')
                    .split_once('/')
                    .map_or("", |p| p.1);
                let len = efs_protected_tail(start.as_bytes(), &mut dst).unwrap();
                assert_eq!(
                    &dst[..len as usize],
                    parts.join("/").as_bytes(),
                    "app {i} {app:?}"
                );
            }
            Err(FsError::OutsideRoot(msg)) => {
                assert_eq!(slot, 0, "app {i} {app:?}");
                let len = efs_app_error(app.as_bytes(), &mut dst).unwrap();
                assert_eq!(&dst[..len as usize], msg.as_bytes(), "app {i} {app:?}");
            }
            Err(e) => panic!("{app:?} {e}"),
        }
        let name = rng.part();
        for (target, s, display, answer) in [
            (
                0,
                &tail,
                "",
                DocumentLease::root(tail.clone(), guard.clone()),
            ),
            (
                1,
                &tail,
                "",
                DocumentLease::directory(dir.clone(), tail.clone(), guard.clone()),
            ),
            (
                2,
                &leaf,
                &*leaf,
                DocumentLease::selected_file(dir.clone(), leaf.clone(), guard.clone()),
            ),
            (
                2,
                &leaf,
                &*name,
                DocumentLease::selected_file_named(
                    dir.clone(),
                    leaf.clone(),
                    name.clone(),
                    guard.clone(),
                ),
            ),
        ] {
            let ok = efs_lease(target, s.as_bytes(), display.as_bytes()).unwrap();
            assert_eq!(ok, answer.is_ok(), "lease {i} {target} {s:?} {display:?}");
            if let Err(e) = answer {
                assert_eq!(e.kind, exact_fs::DocumentErrorKind::InvalidPath);
            }
        }
        assert_eq!(
            efs_quote_size(tail.as_bytes()).unwrap(),
            serde_json::to_vec(&tail).unwrap().len() as u64,
            "quote {i} {tail:?}"
        );

        let mut bytes = rng
            .pick(&["", " ", "\r\n", "\u{2002}", "+", "-", "++", "-+", "000"])
            .as_bytes()
            .to_vec();
        let random = rng.next().to_string();
        bytes.extend_from_slice(
            rng.pick(&[
                "0",
                "1",
                "",
                "600000",
                "600001",
                "2147483647",
                "2147483648",
                "4294967295",
                "4294967296",
                "18446744073709551615",
                "18446744073709551616",
                &random,
                &random,
            ])
            .as_bytes(),
        );
        if i % 4 == 0 {
            bytes.push((i / 4) as u8);
        }
        bytes.extend_from_slice(rng.pick(&["", "", "\n", "\u{85}", "x", "\0"]).as_bytes());
        let arg = stock::argument(Some(&bytes));
        assert_eq!(
            efs_mode(&bytes).unwrap(),
            arg.parse::<u32>().map(|n| n & 4095).unwrap_or(u32::MAX),
            "mode {i} {bytes:?}"
        );
        assert_eq!(
            efs_access_mode(&bytes).unwrap(),
            arg.parse::<i32>()
                .map(|n| n as u32 as u64)
                .unwrap_or(u64::MAX),
            "access {i} {bytes:?}"
        );
        assert_eq!(
            efs_timeout(&bytes).unwrap(),
            arg.parse::<u64>().unwrap_or(0).min(600000),
            "timeout {i} {bytes:?}"
        );
        let mut value = [0];
        let parsed = efs_number(&bytes, false, &mut value)
            .unwrap()
            .then_some(value[0]);
        assert_eq!(
            parsed,
            std::str::from_utf8(&bytes)
                .ok()
                .and_then(|s| s.parse::<u64>().ok()),
            "handle {i} {bytes:?}"
        );

        let alg = rng.pick(&[
            "SHA256", "sHa-256", "SHA384", "Sha-384", "sha512", "sha-512", "sha", "", &leaf,
        ]);
        let size = efs_algorithm(alg.as_bytes()).unwrap();
        file.rewind().unwrap();
        file.write_all(&bytes).unwrap();
        file.set_len(bytes.len() as u64).unwrap();
        file.rewind().unwrap();
        let answer = exact_fs::fs_more::digest(file.try_clone().unwrap(), alg);
        let result = if size == 0 {
            let len = efs_digest_error(alg.as_bytes(), &mut dst).unwrap();
            Err(String::from_utf8(dst[..len as usize].to_vec()).unwrap())
        } else {
            assert!(efs_digest(size, 3, &bytes, &mut [0; 26], &mut [0; 25], &mut dst).unwrap());
            Ok(String::from_utf8(dst[..size as usize * 2].to_vec()).unwrap())
        };
        assert_eq!(result, answer, "digest {i} {alg:?} {bytes:?}");
        done += 1;
    }
    println!("seed {seed} cases {done}");
}
