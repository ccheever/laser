mod limits;
use limits::width;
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
use std::path::{Path, PathBuf};
include!("wire.rs");
pub fn terminal_contract_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("terminal.contract")
}
pub struct LlpReader {
    start: String,
    cache: Vec<(Vec<Entry>, Vec<u8>)>,
    roots: Vec<u8>,
}
fn output(mut write: impl FnMut(&mut [u8]) -> u32) -> Value {
    let mut b = vec![0; 1024];
    loop {
        let n = write(&mut b);
        if n != 0 {
            return read(&mut &b[..n as usize]);
        }
        b.resize(width(b.len() * 2) as usize, 0)
    }
}
fn extend(dst: &mut Vec<Value>, v: &Value) {
    let Value::List(items) = v else {
        unreachable!()
    };
    dst.extend(items.iter().cloned())
}
fn key(p: &Path) -> Vec<u8> {
    let mut bytes = vec![];
    for c in p.components() {
        bytes.extend(c.as_os_str().as_encoded_bytes());
        bytes.push(0);
    }
    bytes
}
fn remember(paths: &mut Vec<u8>, key: &[u8], size: usize) {
    let n = paths.len();
    paths.resize(width(n + size) as usize, 0);
    assert!(k::llp_remember(key, &mut paths[n..]).unwrap())
}
fn encoded(v: Vec<Value>) -> Vec<u8> {
    let mut b = vec![];
    encode(&Value::list(v), &mut b);
    b
}
impl LlpReader {
    pub fn starting_at(path: impl Into<String>) -> Self {
        Self {
            start: path.into(),
            cache: vec![],
            roots: vec![],
        }
    }
    fn acquire(&mut self, root: &Path) -> usize {
        let root_key = key(root);
        let slot = k::llp_locate(&self.roots, &root_key).unwrap();
        if slot >> 32 != 0 {
            let entries = corpus::scan_corpus(root);
            let mut paths = vec![];
            for e in &entries {
                let path = key(&e.path);
                remember(&mut paths, &path, 4 + path.len());
            }
            remember(&mut self.roots, &root_key, (slot >> 32) as usize);
            self.cache.push((entries, paths));
        }
        limits::low(slot) as usize
    }
    fn request(&mut self, op: u32, asked: &str, filter: &str) -> Value {
        let p = Path::new(asked);
        let mut file = false;
        let mut ok = true;
        let mut step = 0;
        let mut root = p;
        let mut path = p.to_path_buf();
        let mut slot = 0;
        let mut count = 0;
        let mut s = String::new();
        loop {
            step = k::llp_request(op, step, file, count != 0, ok, false).unwrap();
            match step {
                1 => file = p.is_file(),
                2 => {
                    root = match k::llp_parent(p.is_dir(), p.parent().is_some()).unwrap() {
                        0 => p,
                        1 => p.parent().unwrap(),
                        _ => Path::new("."),
                    }
                }
                3 => {
                    slot = self.acquire(root);
                    count = self.cache[slot].0.len();
                    if op == 3 {
                        file = p.is_file();
                    }
                    if k::llp_document(file, width(count)).unwrap() == 2 {
                        path = self.cache[slot].0[0].path.clone();
                    }
                }
                4 => match std::fs::read_to_string(&path) {
                    Ok(text) => s = text,
                    Err(_) => ok = false,
                },
                5 | 6 => break,
                7 => return output(|b| k::llp_error(asked.as_bytes(), true, b).unwrap()),
                8 => {
                    return output(|b| {
                        k::llp_error(path.to_string_lossy().as_bytes(), false, b).unwrap()
                    })
                }
                _ => unreachable!(),
            }
        }
        let (entries, paths) = &self.cache[slot];
        let locate = |p: &Path| {
            let at = k::llp_locate(paths, &key(p)).unwrap();
            (at >> 32 == 0).then_some(at as usize)
        };
        let pos = locate(&path);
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
            let mut rows = vec![];
            for &i in &order[..n as usize] {
                let e = &entries[i as usize];
                let row = output(|b| {
                    k::llp_result(
                        e.id.as_bytes(),
                        e.number.as_bytes(),
                        e.title.as_bytes(),
                        e.path.to_string_lossy().as_bytes(),
                        e.kind.as_bytes(),
                        e.status.as_bytes(),
                        width(e.depth),
                        pos == Some(i as usize),
                        ranks[i as usize],
                        b,
                    )
                    .unwrap()
                });
                encode(&row, &mut rows)
            }
            return output(|b| {
                k::llp_results(
                    root.to_string_lossy().as_bytes(),
                    width(entries.len()),
                    n,
                    &rows,
                    b,
                )
                .unwrap()
            });
        }
        let filename = path.to_string_lossy();
        let neighbors =
            k::llp_neighbors(pos.map(width).unwrap_or(u32::MAX), width(entries.len())).unwrap();
        let get = |i: u32| {
            entries
                .get(i as usize)
                .map(|e| e.path.to_string_lossy())
                .unwrap_or_default()
        };
        let (mut rows, mut outline, mut marks, mut links) = (vec![], vec![], vec![], vec![]);
        for (kind, level, label, body) in blocks(&s) {
            let i = width(rows.len());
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
                let end = k::llp_link(href.as_bytes()).unwrap() as usize;
                let clean = &href[..end];
                let target = root.join(clean);
                let found = locate(&target);
                let mut probe =
                    k::llp_probe(href.as_bytes(), found.is_some(), false, false).unwrap();
                if probe == 3 {
                    probe = k::llp_probe(href.as_bytes(), false, true, target.is_file()).unwrap();
                }
                let (path, number, title) = match probe {
                    0 => continue,
                    1 => (String::new(), "", ""),
                    2 => {
                        let e = &entries[found.unwrap()];
                        (
                            e.path.display().to_string(),
                            e.number.as_str(),
                            e.title.as_str(),
                        )
                    }
                    4 => (target.display().to_string(), "", clean),
                    _ => unreachable!(),
                };
                links.push(output(|b| {
                    k::llp_reference(
                        width(links.len()),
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
        let hits = width(marks.len());
        let [rows, outline, marks, links] = [rows, outline, marks, links].map(encoded);
        output(|b| {
            k::llp_page(
                filename.as_bytes(),
                e.map_or("", |x| &x.number).as_bytes(),
                e.map_or(fallback, |x| &x.title).as_bytes(),
                e.map_or("", |x| &x.kind).as_bytes(),
                e.map_or("", |x| &x.status).as_bytes(),
                &rows,
                &outline,
                &marks,
                &links,
                get(u32::try_from(neighbors >> 32).unwrap()).as_bytes(),
                get(limits::low(neighbors)).as_bytes(),
                hits,
                b,
            )
            .unwrap()
        })
    }
}
impl CallHandler for LlpReader {
    fn call(&mut self, source: &str, args: &[Value]) -> Result<Value, String> {
        let get = |i| args.get(i).and_then(Value::as_str).unwrap_or("");
        match k::llp_reader(source.as_bytes()).unwrap() {
            1 => Ok(output(|b| {
                k::llp_start(source.as_bytes(), self.start.as_bytes(), b).unwrap()
            })),
            op @ 2..=3 => Ok(self.request(op, get(0), get(1))),
            _ => Err(output(|b| k::llp_start(source.as_bytes(), b"", b).unwrap())
                .as_str()
                .unwrap()
                .into()),
        }
    }
}
fn blocks(s: &str) -> Vec<(String, u32, String, String)> {
    let mut result = vec![];
    for (tag, label, body) in markdown::segments(s) {
        let mut widths = vec![0; body.len() + 1];
        let mut b = vec![
            0;
            (256 + 40 * width(body.len()) as usize + width(label.len()) as usize)
                .min(1 << 20)
        ];
        loop {
            let n =
                k::llp_blocks(tag, label.as_bytes(), body.as_bytes(), &mut widths, &mut b).unwrap();
            if n == 0 {
                b.resize(width(b.len() * 2) as usize, 0);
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
                    (0..=6)
                        .find(|level| Some(f64::from(*level)) == f[1].as_number())
                        .expect("invalid K block level"),
                    f[2].as_str().unwrap().into(),
                    f[3].as_str().unwrap().into(),
                ))
            }
            break;
        }
    }
    result
}
