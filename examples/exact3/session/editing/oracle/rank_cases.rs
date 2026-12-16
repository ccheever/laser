#[cfg(not(adapted))]
struct EditPaths(Vec<PathBuf>);
#[cfg(not(adapted))]
impl EditPaths {
    fn new<'a>(files: impl Iterator<Item = &'a PathBuf>) -> Self {
        Self(files.cloned().collect())
    }
    fn find(&self, key: &Path) -> Option<usize> {
        self.0.binary_search_by(|p| p.as_path().cmp(key)).ok()
    }
}
fn rank_cases() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let names: &[&[u8]] = &[
        b"b", b"//a", b"///", b".", b"./a", b"..", b"../a", b"", b"a", b"/a/b", b"/b", b"a/../",
        b"a/b", b"a/b/c", b"\xff", b"./\xff", b"\0", b"./..", b"z",
    ];
    let mut keys: Vec<_> = names
        .iter()
        .map(|s| PathBuf::from(OsStr::from_bytes(s)))
        .collect();
    keys.sort();
    keys.dedup();
    let paths = EditPaths::new(keys.iter());
    let raw = keys
        .iter()
        .map(|p| p.as_os_str().as_bytes())
        .collect::<Vec<_>>();
    for &query in names.iter().chain(
        [
            &b"a/./b"[..],
            b"/a//./b",
            b"z/",
            b"./b",
            b"/..",
            b"c",
            b"\xfe",
            b"./",
            b"a/b/..",
            b"/b/c",
            b"a//.",
            b".././a",
            b"././a",
        ]
        .iter(),
    ) {
        let rank = paths.find(Path::new(OsStr::from_bytes(query)));
        println!("{}", serde_json::json!(["rank", raw, query, rank]));
    }
}

#[cfg(adapted)]
pub fn rank_generated() -> usize {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let mut seed = 0x9b58eac42571607bu64;
    let mut make = || {
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 13) as usize
        };
        let pieces: &[&[u8]] = &[
            b"a",
            b"a0",
            b"/",
            b"////",
            b".",
            b"./",
            b"..",
            b"../",
            b"./a",
            b"/b",
            b"\0",
            b"\xff",
            b"\xc3\xa9",
            b"\x80",
            b"",
        ];
        let mut raw = Vec::new();
        for _ in 0..next() % 10 {
            raw.extend_from_slice(pieces[next() % pieces.len()]);
        }
        PathBuf::from(OsStr::from_bytes(&raw))
    };
    for _ in 0..50_000 {
        let mut keys: Vec<_> = (0..10).map(|_| make()).collect();
        keys.sort();
        keys.dedup();
        let paths = EditPaths::new(keys.iter());
        for i in 0..20 {
            let query = if i < keys.len() {
                keys[i].clone()
            } else {
                make()
            };
            assert_eq!(
                paths.find(&query),
                keys.binary_search(&query).ok(),
                "{keys:?} {query:?}"
            );
        }
    }
    1_000_000
}

#[cfg(adapted)]
impl<'a> SourceFiles<'a> {
    fn new() -> Self {
        Self::capture(Vec::new())
    }
    fn insert(&mut self, path: PathBuf, value: (&'a str, File)) {
        self.rows.push((path, value));
        *self = Self::capture(std::mem::take(&mut self.rows));
    }
    fn contains_key(&self, path: &Path) -> bool {
        self.get(path).is_some()
    }
}
fn file_cases() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let names: &[&[u8]] = &[
        b"b", b"a", b"/a/b", b"/a//./b", b"./a", b"b/", b"\xff", b"a/.", b"../a", b"a", b"/", b"//",
    ];
    let labels: Vec<_> = (0..names.len()).map(|n| n.to_string()).collect();
    for n in 0..=names.len() {
        for reverse in [false, true] {
            let mut keys = names[..n].to_vec();
            if reverse {
                keys.reverse();
            }
            let rows: Vec<_> = keys
                .iter()
                .zip(&labels)
                .map(|(name, label)| {
                    let key = PathBuf::from(OsStr::from_bytes(name));
                    (
                        key,
                        (
                            label.as_str(),
                            contract_syntax::parse("component App\n  view\n    text \"A\"\n")
                                .unwrap(),
                        ),
                    )
                })
                .collect();
            #[cfg(not(adapted))]
            let files = {
                let mut files = SourceFiles::new();
                for (path, (before, file)) in rows {
                    // SOURCE_INSERT
                }
                files
            };
            #[cfg(adapted)]
            let files = SourceFiles::capture(rows);
            let mut observed = Vec::new();
            for (key, (label, _)) in files.iter() {
                let raw = key.as_os_str().as_bytes();
                let first = keys.iter().position(|k| *k == raw).unwrap();
                observed.extend([first + 1, label.parse::<usize>().unwrap() + 1]);
            }
            println!("{}", serde_json::json!(["files", keys, observed]));
        }
    }
}
