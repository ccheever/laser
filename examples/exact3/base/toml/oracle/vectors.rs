use std::fmt::Write;
include!(env!("POSITION"));

fn literal(s: &[u8]) -> String {
    let mut result = String::new();
    for b in s {
        write!(result, "\\x{b:02x}").unwrap();
    }
    result
}

fn main() {
    replay();
    let extra: &[(&[u8], usize)] = &[
        (b"", 5),
        (b"\n\nxy", 2),
        (b"aa\n\nB\nc", 6),
        (b"\n\xc3\xa9", 9),
        (b"\n\xc3\xa9\n", 2),
        (b"\n\xc3\xa9\xc3\xa9", 4),
        (b"ab\xff\x80", 3),
        (b"\xf0\x9f\x80\x81", 3),
        (b"a\nb", 1),
    ];
    for (i, &(bytes, index)) in CASES.iter().chain(extra).enumerate() {
        let (line, col) = translate_position(bytes, index);
        println!("pub fn test_position_{i}() -> bool:\n\treturn base_toml_position(s: b\"{}\", index: {index})=={}", literal(bytes), ((line as u64)<<32) | (col as u64));
    }
}

include!("cases.rs");
use toml::de::{DeTable, DeValue};
use toml::Spanned;

#[derive(Default)]
struct Trace {
    count: u32,
    data: Vec<u8>,
}

fn word(buf: &mut Vec<u8>, x: u32) {
    buf.extend(x.to_le_bytes());
}
fn bytes(buf: &mut Vec<u8>, s: &[u8]) {
    word(buf, s.len() as u32);
    buf.extend(s);
}

impl Trace {
    fn table(&mut self, t: &DeTable, values: &toml::Table, parent: u32) {
        for (key, v) in t.iter() {
            let k = key.get_ref().as_ref();
            self.row(parent, key.span(), k, v, &values[k]);
        }
    }
    fn row(
        &mut self,
        parent: u32,
        ks: std::ops::Range<usize>,
        key: &str,
        d: &Spanned<DeValue>,
        v: &Value,
    ) {
        self.count += 1;
        let id = self.count;
        let buf = &mut self.data;
        let (tag, date, payload, string) = fields(v);
        for w in [
            parent,
            tag,
            ks.start as u32,
            ks.end as u32,
            d.span().start as u32,
            d.span().end as u32,
            date,
        ] {
            word(buf, w);
        }
        buf.extend(payload.to_le_bytes());
        bytes(buf, key.as_bytes());
        bytes(buf, string.as_bytes());
        match (d.get_ref(), v) {
            (DeValue::Table(t), Value::Table(v)) => self.table(t, v, id),
            (DeValue::Array(a), Value::Array(v)) => {
                for (src, x) in a.iter().zip(v) {
                    self.row(id, 0..0, "", src, x)
                }
            }
            _ => {}
        }
    }
}

fn vector(s: &[u8]) -> Vec<u8> {
    let mut buf = vec![];
    bytes(&mut buf, s);
    match answer(s) {
        Err(e) => {
            buf.extend(e.to_le_bytes());
            if let Ok(doc) = std::str::from_utf8(s) {
                let err = toml::from_str::<Value>(doc).unwrap_err();
                word(&mut buf, err.span().map_or(0, |r| r.len() as u32));
                bytes(&mut buf, err.to_string().as_bytes());
            } else {
                word(&mut buf, u32::MAX)
            }
        }
        Ok(v) => {
            let doc = std::str::from_utf8(s).unwrap();
            let de = DeTable::parse(doc).unwrap();
            let mut trace = Trace::default();
            trace.table(de.get_ref(), v.as_table().unwrap(), 0);
            buf.extend(((trace.count as i64 + 1) * 16).to_le_bytes());
            buf.extend(trace.data);
        }
    }
    buf
}

fn replay() {
    let mut input = Vec::new();
    let mut file = Vec::new();
    let mut index = String::new();
    let mut errors = String::from("&[\n");
    for (i, (name, s)) in fixtures()
        .into_iter()
        .chain(boundaries())
        .chain(fuzz(256))
        .chain(corpus_fuzz(128))
        .enumerate()
    {
        // Generate answers before the integration overlay replaces the parser.
        if let Ok(doc) = std::str::from_utf8(&s) {
            if let Err(err) = doc.parse::<toml::Table>() {
                writeln!(errors, "({doc:?}, {:?}, {:?}, {:?}),",
                         err.span(), err.message(), err.to_string()).unwrap();
            }
        }
        let data = vector(&s);
        file.extend(&data);
        input.extend(&data);
        writeln!(index, "{i} {name}").unwrap();
        if i % 8 == 7 || input.len() >= 3000 {
            emit(i, &input);
            input.clear();
        }
    }
    if !input.is_empty() {
        emit(index.lines().count() - 1, &input);
    }
    let work = std::path::PathBuf::from(std::env::var("LIBDIR").unwrap());
    std::fs::write(work.join("vectors.bin"), file).unwrap();
    errors.push_str("]\n");
    std::fs::write(work.join("diagnostics.rs"), errors).unwrap();
    std::fs::write(work.join("index.txt"), index).unwrap();
}
fn emit(i: usize, input: &[u8]) {
    println!(
        "@export_abi\npub fn test_bt_{i}() -> u32:\n\treturn bt_replay(b\"{}\")",
        literal(input)
    );
}
