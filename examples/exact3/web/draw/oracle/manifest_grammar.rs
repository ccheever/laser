// R11 for the json-value and publication-files roots.
//
// manifests: one million random serde_json Values (any JSON at the top and
// in rows; keys drawn from the drawer fields, near misses, escapes, control
// characters, astral scalars and the empty key; strings, u64 at the u32 and
// u64 edges, negatives, floats, null, booleans, arrays and nested objects)
// written with serde_json::to_vec. K's key list and every row's projection
// (plus an absent name) are compared with serde's own as_object, get,
// as_str and as_u64.
//
// inserts: one million random BTreeMap<String, Vec<u8>> with a random key
// inserted (often an existing one), flat before and after, against
// web_draw_publish_input. And every emit input of the six Rust vectors
// published into random asset maps, where the map after must equal the
// BTreeMap before with K's own emitted pairs inserted in order.
use serde_json::{Map, Value};
use std::collections::BTreeMap;

// DRAW_BULK_N shortens a local trial; the check uses the default.
pub fn total() -> u64 {
    std::env::var("DRAW_BULK_N").ok().and_then(|n| n.parse().ok()).unwrap_or(1_000_000)
}

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const KEYS: &[&str] = &[
    "wasm", "args", "memory_pages", "Wasm", "wasm ", "memory_page", "args\0", "", "\"", "\\", "\n\u{1}",
    "é", "\u{10ffff}", "d", "paint", "map", "z", "a.b", "\u{7f}",
];

fn text(r: &mut Rng) -> String {
    let pool = ['a', 'é', '"', '\\', '\n', '\u{0}', '\u{1f}', '\u{7f}', '\u{2028}', '\u{10ffff}', '.', '/'];
    (0..r.below(6)).map(|_| pool[r.below(pool.len() as u64) as usize]).collect()
}

fn key(r: &mut Rng) -> String {
    if r.below(4) == 0 { text(r) } else { KEYS[r.below(KEYS.len() as u64) as usize].to_string() }
}

fn value(r: &mut Rng, depth: u32) -> Value {
    match r.below(if depth > 2 { 9 } else { 11 }) {
        0 => Value::Null,
        1 => Value::Bool(r.below(2) == 0),
        2 => {
            let pick = [0, 1, 65536, 65537, u32::MAX as u64, 1 << 32, u64::MAX, r.next(), r.below(70000)];
            Value::from(pick[r.below(pick.len() as u64) as usize])
        }
        3 => Value::from(-(r.below(1 << 40) as i64) - 1),
        4 => Value::from(f64::from_bits(r.next()) % 1e6 + 0.5).clone(),
        5 => Value::from([1.0, 0.0, -0.0, 1e300, 65536.0][r.below(5) as usize]),
        6 | 7 | 8 => Value::String(text(r)),
        9 => Value::Array((0..r.below(3)).map(|_| value(r, depth + 1)).collect()),
        _ => object(r, depth + 1),
    }
}

fn object(r: &mut Rng, depth: u32) -> Value {
    let mut m = Map::new();
    for _ in 0..r.below(5) {
        m.insert(key(r), value(r, depth));
    }
    Value::Object(m)
}

pub fn manifests<N, R>(mut names: N, mut row: R) -> (u64, u64, u64, Option<String>)
where
    N: FnMut(&[u8]) -> (u32, Vec<u8>),
    R: FnMut(&[u8], &[u8]) -> (u32, u64, Vec<u8>),
{
    let mut r = Rng(0x1d2c_3b4a_5968_7f01);
    let (mut docs, mut rows, mut different, mut first) = (0, 0, 0, None);
    while docs < total() {
        if docs % 100_000 == 0 { eprintln!("manifests {docs}"); }
        let top = if r.below(20) == 0 { value(&mut r, 0) } else {
            let mut m = Map::new();
            for _ in 0..r.below(4) {
                let row = if r.below(6) == 0 { value(&mut r, 1) } else { object(&mut r, 1) };
                m.insert(key(&mut r), row);
            }
            Value::Object(m)
        };
        docs += 1;
        let bytes = serde_json::to_vec(&top).unwrap();
        let mut keys = Vec::new();
        for k in top.as_object().into_iter().flat_map(|o| o.keys()) {
            crate::wire::bytes(&mut keys, k.as_bytes());
        }
        let want = (top.is_object() as u32, keys);
        let got = names(&bytes);
        if got != want {
            different += 1;
            first.get_or_insert_with(|| format!("names {top} rust {want:?} k {got:?}"));
        }
        let Some(map) = top.as_object() else { continue };
        let mut asked: Vec<String> = map.keys().cloned().collect();
        asked.push(key(&mut r));
        for name in asked {
            rows += 1;
            let v = map.get(&name).unwrap_or(&Value::Null);
            let flags = v.get("args").is_some() as u32 | (v["wasm"].as_str().is_some() as u32) << 1;
            let want = (flags, v["memory_pages"].as_u64().unwrap_or(0), v["wasm"].as_str().unwrap_or("").as_bytes().to_vec());
            let got = row(&bytes, name.as_bytes());
            if got != want {
                different += 1;
                first.get_or_insert_with(|| format!("row {name:?} of {top} rust {want:?} k {got:?}"));
            }
        }
    }
    (docs, rows, different, first)
}

pub fn flat(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    for (path, content) in files {
        out.extend((path.len() as u32).to_le_bytes());
        out.extend(path.as_bytes());
        out.extend((content.len() as u32).to_le_bytes());
        out.extend(content);
    }
    out
}

pub fn files(r: &mut Rng) -> BTreeMap<String, Vec<u8>> {
    let mut m = BTreeMap::new();
    for _ in 0..r.below(12) {
        let content = (0..r.below(9)).map(|_| r.next() as u8).collect();
        m.insert(key(r), content);
    }
    m
}

pub fn inserts<I>(mut insert: I) -> (u64, u64, Option<String>)
where
    I: FnMut(&[u8], &[u8], &[u8]) -> Vec<u8>,
{
    let mut r = Rng(0x7e57_ab1e_0dd5_eed5);
    let (mut n, mut different, mut first) = (0, 0, None);
    while n < total() {
        if n % 100_000 == 0 { eprintln!("inserts {n}"); }
        n += 1;
        let mut m = files(&mut r);
        let before = flat(&m);
        let k = if !m.is_empty() && r.below(2) == 0 {
            m.keys().nth(r.below(m.len() as u64) as usize).unwrap().clone()
        } else { key(&mut r) };
        let content: Vec<u8> = (0..r.below(9)).map(|_| r.next() as u8).collect();
        m.insert(k.clone(), content.clone());
        let got = insert(&before, k.as_bytes(), &content);
        if got != flat(&m) {
            different += 1;
            first.get_or_insert_with(|| format!("insert {k:?} into {before:?}"));
        }
    }
    (n, different, first)
}
