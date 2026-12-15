pub mod corpus;
pub mod terminal_links {
    include!(concat!(env!("OUT_DIR"), "/terminal_links.rs"));
}
mod k {
    include!(env!("APP_BINDINGS"));
}
mod markdown;
use corpus::Entry;
use exact_plan::Value;
use exact_terminal::CallHandler;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};
include!("wire.rs");
pub fn terminal_contract_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("terminal.contract")
}
pub struct LlpReader {
    start: String,
    cache: HashMap<PathBuf, Vec<Entry>>,
}
fn output(mut write: impl FnMut(&mut [u8]) -> u32) -> Value {
    let mut b = vec![0; 1024];
    loop {
        let n = write(&mut b);
        if n != 0 {
            return read(&mut &b[..n as usize]);
        }
        b.resize(b.len() * 2, 0)
    }
}
fn extend(dst: &mut Vec<Value>, v: &Value) {
    let Value::List(items) = v else {
        unreachable!()
    };
    dst.extend(items.iter().cloned())
}
impl LlpReader {
    pub fn starting_at(path: impl Into<String>) -> Self {
        Self {
            start: path.into(),
            cache: HashMap::new(),
        }
    }
    fn request(&mut self, op: u32, asked: &str, filter: &str) -> Value {
        let p = Path::new(asked);
        let root = if p.is_dir() {
            p
        } else {
            p.parent().unwrap_or(Path::new("."))
        };
        let entries = self
            .cache
            .entry(root.to_owned())
            .or_insert_with(|| corpus::scan_corpus(root));
        let current = if p.is_file() {
            Some(p)
        } else {
            entries.first().map(|e| e.path.as_path())
        };
        if op == 3 {
            let ranks: Vec<_> = entries
                .iter()
                .map(|e| {
                    k::llp_rank(
                        e.number.as_bytes(),
                        e.title.as_bytes(),
                        e.body.as_bytes(),
                        filter.as_bytes(),
                    )
                    .unwrap()
                })
                .collect();
            let mut order = vec![0; entries.len()];
            let n = k::llp_index(&ranks, &mut order).unwrap();
            let rows = order[..n as usize]
                .iter()
                .map(|&i| {
                    let e = &entries[i as usize];
                    Value::record(vec![
                        Value::str(&e.id),
                        Value::str(&e.number),
                        Value::str(&e.title),
                        Value::str(&e.path.to_string_lossy()),
                        Value::str(&e.kind),
                        Value::str(&e.status),
                        Value::Number(e.depth as f64),
                        Value::Bool(current == Some(&e.path)),
                        Value::Number(ranks[i as usize] as u32 as f64),
                    ])
                })
                .collect();
            return Value::record(vec![
                Value::str(&root.to_string_lossy()),
                Value::Number(entries.len() as f64),
                Value::Number(n as f64),
                Value::list(rows),
            ]);
        }
        let Some(path) = current else {
            return output(|b| k::llp_error(asked.as_bytes(), true, b).unwrap());
        };
        let filename = path.to_string_lossy();
        let Ok(s) = std::fs::read_to_string(path) else {
            return output(|b| k::llp_error(filename.as_bytes(), false, b).unwrap());
        };
        let pos = entries.iter().position(|e| e.path == path);
        let get = |i: Option<usize>| {
            i.and_then(|j| entries.get(j))
                .map_or(Value::str(""), |e| Value::str(&e.path.to_string_lossy()))
        };
        let (mut rows, mut outline, mut marks, mut links) = (vec![], vec![], vec![], vec![]);
        for (kind, level, label, body) in blocks(&s) {
            let i = rows.len() as u32;
            let Value::Record(row) = output(|b| {
                k::llp_page_row(
                    i,
                    kind.as_bytes(),
                    level,
                    label.as_bytes(),
                    body.as_bytes(),
                    filter.as_bytes(),
                    b,
                )
                .unwrap()
            }) else {
                unreachable!()
            };
            rows.push(row[0].clone());
            extend(&mut outline, &row[1]);
            extend(&mut marks, &row[2]);
            for (text, href) in markdown::links(&body) {
                if href.is_empty() {
                    continue;
                }
                let end = k::llp_link(href.as_bytes()).unwrap() as usize;
                let clean = &href[..end];
                let target = root.join(clean);
                let mut path = String::new();
                let mut number = "";
                let mut title = "";
                if end > 0 {
                    if let Some(e) = entries.iter().find(|e| e.path == target) {
                        path = e.path.display().to_string();
                        number = &e.number;
                        title = &e.title
                    } else if target.is_file() {
                        path = target.display().to_string();
                        title = clean
                    }
                }
                links.push(output(|b| {
                    k::llp_reference(
                        links.len() as u32,
                        i,
                        text.as_bytes(),
                        href.as_bytes(),
                        path.as_bytes(),
                        number.as_bytes(),
                        title.as_bytes(),
                        b,
                    )
                    .unwrap()
                }));
            }
        }
        let e = pos.map(|j| &entries[j]);
        let fallback = path
            .file_name()
            .and_then(|x| x.to_str())
            .unwrap_or("Document");
        Value::record(vec![
            Value::str(&filename),
            Value::str(e.map_or("", |x| &x.number)),
            Value::str(e.map_or(fallback, |x| &x.title)),
            Value::str(e.map_or("", |x| &x.kind)),
            Value::str(e.map_or("", |x| &x.status)),
            Value::str(""),
            Value::Bool(false),
            Value::list(rows),
            Value::list(outline),
            Value::Number(marks.len() as f64),
            Value::list(marks),
            Value::list(links),
            get(pos.and_then(|j| j.checked_sub(1))),
            get(pos.map(|j| j + 1)),
        ])
    }
}
impl CallHandler for LlpReader {
    fn call(&mut self, source: &str, args: &[Value]) -> Result<Value, String> {
        let get = |i| args.get(i).and_then(Value::as_str).unwrap_or("");
        match k::llp_reader(source.as_bytes()).unwrap() {
            1 => Ok(Value::record(vec![Value::str(&self.start)])),
            op @ 2..=3 => Ok(self.request(op, get(0), get(1))),
            _ => Err(format!("unknown llp reader source `{source}`")),
        }
    }
}
fn blocks(s: &str) -> Vec<(String, u32, String, String)> {
    let mut result = vec![];
    for (tag, label, body) in markdown::segments(s) {
        let mut widths = vec![0; body.len() + 1];
        let mut b = vec![0; 256 + 40 * body.len() + label.len()];
        loop {
            let n =
                k::llp_blocks(tag, label.as_bytes(), body.as_bytes(), &mut widths, &mut b).unwrap();
            if n == 0 {
                b.resize(b.len() * 2, 0);
                continue;
            }
            let Value::List(items) = read(&mut &b[..n as usize]) else {
                unreachable!()
            };
            for item in items.iter() {
                let Value::Record(f) = item else {
                    unreachable!()
                };
                result.push((
                    f[0].as_str().unwrap().into(),
                    f[1].as_number().unwrap() as u32,
                    f[2].as_str().unwrap().into(),
                    f[3].as_str().unwrap().into(),
                ))
            }
            break;
        }
    }
    result
}
