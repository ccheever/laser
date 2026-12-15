use super::{k, read, Value};
use std::path::{Path, PathBuf};
#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub number: String,
    pub number_lower: String,
    pub sort_key: Vec<u32>,
    pub title: String,
    pub title_lower: String,
    pub path: PathBuf,
    pub kind: String,
    pub status: String,
    pub depth: usize,
    pub body: String,
    pub body_lower: String,
}
pub fn discover_default_root(cwd: &Path) -> PathBuf {
    let mut cur = cwd;
    loop {
        let candidate = cur.join("llp");
        match k::llp_root(candidate.is_dir(), cur.parent().is_some()).unwrap() {
            1 => return candidate,
            2 => cur = cur.parent().unwrap(),
            _ => return cwd.to_owned(),
        }
    }
}
pub fn count_ci(s: &str, q: &str) -> usize {
    k::llp_count(s.as_bytes(), q.as_bytes()).unwrap() as usize
}
pub fn parse_llp_number(s: &str) -> (String, Vec<u32>) {
    let mut keys = vec![0; s.len()];
    let v = k::llp_number(s.as_bytes(), &mut keys).unwrap();
    keys.truncate(v as u32 as usize);
    (s[..(v >> 32) as usize].into(), keys)
}
pub fn scan_corpus(dir: &Path) -> Vec<Entry> {
    let mut entries = vec![];
    let mut index = vec![];
    let mut keys = vec![];
    let mut names = vec![];
    for item in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = item.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !path.is_file() || !k::llp_scan(name.as_bytes()).unwrap() {
            continue;
        }
        let body = std::fs::read_to_string(&path).unwrap_or_default();
        let mut sort_key = vec![0; name.len()];
        let mut b = vec![0; 128 + 4 * name.len() + 5 * body.len()];
        let n = k::llp_entry(name.as_bytes(), body.as_bytes(), &mut sort_key, &mut b).unwrap();
        let Value::Record(r) = read(&mut &b[..n as usize]) else {
            unreachable!()
        };
        let string = |i: usize| r[i].as_str().unwrap().to_string();
        sort_key.truncate(r[2].as_number().unwrap() as usize);
        index.extend([
            keys.len() as u32,
            sort_key.len() as u32,
            names.len() as u32,
            name.len() as u32,
        ]);
        keys.extend(&sort_key);
        names.extend(name.as_bytes());
        entries.push(Some(Entry {
            id: string(0),
            number: string(1),
            number_lower: string(1),
            sort_key,
            depth: r[3].as_number().unwrap() as usize,
            title: string(4),
            title_lower: string(5),
            kind: string(6),
            status: string(7),
            path,
            body,
            body_lower: string(8),
        }));
    }
    let mut order = vec![0; entries.len()];
    assert!(k::llp_order(&index, &keys, &names, &mut order).unwrap());
    order
        .into_iter()
        .map(|i| entries[i as usize].take().unwrap())
        .collect()
}
