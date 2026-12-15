use super::{
    k,
    limits::{low, width},
    read, Value,
};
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
    let mut keys = vec![0; width(s.len()) as usize];
    let v = k::llp_number(s.as_bytes(), &mut keys).unwrap();
    keys.truncate(low(v) as usize);
    (s[..(v >> 32) as usize].into(), keys)
}
pub fn scan_corpus(dir: &Path) -> Vec<Entry> {
    let mut entries = vec![];
    let mut index = vec![];
    let mut keys = vec![];
    let mut names = vec![];
    let mut rd = None;
    let mut path = PathBuf::new();
    let mut body = String::new();
    let mut step = 0;
    let mut result = 1;
    loop {
        let name = path.file_name().unwrap_or_default().as_encoded_bytes();
        step = k::llp_directory(step, result, name, false).unwrap();
        match step {
            1 => {
                rd = std::fs::read_dir(dir).ok();
                result = if rd.is_some() { 1 } else { 2 };
            }
            2 => {
                result = match rd.as_mut().unwrap().next() {
                    None => 0,
                    Some(Ok(item)) => {
                        path = item.path();
                        1
                    }
                    Some(Err(_)) => 2,
                }
            }
            3 => result = if path.is_file() { 1 } else { 2 },
            4 => {
                result = match std::fs::read_to_string(&path) {
                    Ok(s) => {
                        body = s;
                        1
                    }
                    Err(_) => 2,
                }
            }
            7 => drop(rd.take()),
            8 => break,
            5 | 6 => {
                if step == 6 {
                    body.clear();
                }
                let name = std::str::from_utf8(name).unwrap();
                let mut sort_key = vec![0; name.len()];
                let mut b = vec![0; width(128 + 4 * name.len() + 5 * body.len()) as usize];
                let n =
                    k::llp_entry(name.as_bytes(), body.as_bytes(), &mut sort_key, &mut b).unwrap();
                let Value::Record(r) = read(&mut &b[..n as usize]) else {
                    unreachable!()
                };
                let string = |i: usize| r[i].as_str().unwrap().to_string();
                sort_key.truncate(r[2].as_number().unwrap() as usize);
                let (i, kp, np) = (index.len(), keys.len(), names.len());
                index.resize(width(i + 4) as usize, 0);
                keys.resize(width(kp + sort_key.len()) as usize, 0);
                names.resize(width(np + name.len()) as usize, 0);
                assert!(k::llp_append(
                    name.as_bytes(),
                    &sort_key,
                    width(i),
                    width(kp),
                    width(np),
                    &mut index,
                    &mut keys,
                    &mut names
                )
                .unwrap());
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
                    path: std::mem::take(&mut path),
                    body: std::mem::take(&mut body),
                    body_lower: string(8),
                }));
            }
            _ => unreachable!(),
        }
    }
    let mut order = vec![0; entries.len()];
    assert!(k::llp_order(&index, &keys, &names, &mut order).unwrap());
    order
        .into_iter()
        .map(|i| entries[i as usize].take().unwrap())
        .collect()
}
