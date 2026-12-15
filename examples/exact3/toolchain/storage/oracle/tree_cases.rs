use std::{
    fs::{DirBuilder, OpenOptions, Permissions},
    io::Write,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
};
type Files = BTreeMap<String, (Vec<u8>, bool)>;
include!("tree.rs");

fn tree_snapshot(root: &Path) -> Vec<(String, u32, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, rows: &mut Vec<(String, u32, Vec<u8>)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let m = fs::symlink_metadata(&path).unwrap();
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            let data = if m.is_dir() {
                walk(root, &path, rows);
                vec![]
            } else if m.is_symlink() {
                vec![]
            } else {
                let mut bytes = fs::read(&path).unwrap();
                if name == ".complete.json" && bytes != b"old" {
                    let mut marker: Complete = serde_json::from_slice(&bytes).unwrap();
                    let mut actual = BTreeMap::new();
                    stamps(root, root, &mut actual).unwrap();
                    assert_eq!(marker.files, actual);
                    // Identities and times must match that tree, not the
                    // independent files created under the sibling root.
                    for s in marker.files.values_mut() {
                        s.modified = (0, 0);
                        s.changed = (0, 0);
                        s.inode = 0;
                        s.device = 0;
                    }
                    bytes = serde_json::to_vec(&marker).unwrap();
                }
                bytes
            };
            rows.push((name, m.mode(), data));
        }
    }
    let mut rows = Vec::new();
    if root.exists() {
        walk(root, root, &mut rows);
    }
    rows.sort();
    rows
}

pub fn tree_pairs() -> usize {
    let a = Path::new("tree-stock");
    let b = Path::new("tree-laser");
    for case in 0..12 {
        let mut files = Files::from([("manifest.json".to_owned(), (b"{} ".to_vec(), false))]);
        if case != 0 {
            files.insert("bin/a".into(), (vec![1; 37], true));
            files.insert("bin/empty".into(), (vec![], true));
            files.insert("z/\u{03bb}/tail".into(), (vec![1; 65537], false));
        }
        if case == 9 {
            files.insert("bin".into(), (vec![2], true));
        }
        if case == 10 {
            files.insert("bin/a/child".into(), (vec![3], false));
        }
        if case == 11 {
            files.insert("z/\u{03bb}/x\ny".into(), (vec![3], false));
        }
        for dir in [a, b] {
            if dir.exists() {
                fs::remove_dir_all(dir).unwrap();
            }
            if case == 1 {
                continue;
            }
            fs::create_dir(dir).unwrap();
            match case {
                2 => fs::write(dir.join("manifest.json"), b"old").unwrap(),
                3 => fs::write(dir.join(".complete.json"), b"old").unwrap(),
                4 => fs::create_dir(dir.join(".complete.json")).unwrap(),
                5 => fs::write(dir.join("bin"), b"old").unwrap(),
                6 => symlink("missing", dir.join("stray")).unwrap(),
                7 => fs::write(dir.join("another"), b"other").unwrap(),
                8 => fs::create_dir_all(dir.join("z/\u{03bb}/tail")).unwrap(),
                _ => {}
            }
        }
        let view = |v: Result<()>| v.map_err(|e| (e.code, e.reason, e.remedy));
        let stock = view(write_tree(a, "hash", u64::MAX, files.clone()));
        let got = view(cache_write_tree(b, "hash", u64::MAX, files));
        assert_eq!(stock, got, "write_tree {case}");
        assert_eq!(tree_snapshot(a), tree_snapshot(b), "visible files {case}");
        for dir in [a, b] {
            if dir.exists() {
                fs::remove_dir_all(dir).unwrap();
            }
        }
    }
    12
}
