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
    for (i, &(bytes, index)) in CASES.iter().enumerate() {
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
        let mut payload = 0u64;
        let mut string = "";
        let tag = match v {
            Value::Table(_) => 1,
            Value::Array(_) => 5,
            Value::Integer(i) => {
                payload = *i as u64;
                7
            }
            Value::Float(x) => {
                payload = x.to_bits();
                8
            }
            Value::Boolean(b) => {
                payload = *b as u64;
                9
            }
            Value::String(s) => {
                string = s;
                14
            }
            Value::Datetime(x) => {
                let mut time = 0u32;
                let mut ns = 0;
                if let Some(t) = x.time {
                    time = t.hour as u32
                        | (t.minute as u32) << 5
                        | t.second.map_or(0, |t| t as u32 + 1) << 11;
                    ns = t.nanosecond.map_or(0, |n| n + 1);
                }
                if let Some(offset) = x.offset {
                    time |= match offset {
                        toml::value::Offset::Z => 1 << 30,
                        toml::value::Offset::Custom { minutes } => {
                            (2 << 30) | (((minutes + 1440) as u32) << 18)
                        }
                    };
                }
                payload = time as u64 | (ns as u64) << 32;
                match (x.date, x.time, x.offset) {
                    (None, _, _) => 11,
                    (_, None, _) => 10,
                    (_, _, None) => 12,
                    _ => 13,
                }
            }
        };
        let date = match v {
            Value::Datetime(x) => x.date.map_or(0, |d| {
                (d.year as u32) << 16 | (d.month as u32) << 8 | d.day as u32
            }),
            _ => string.len() as u32,
        };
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
        Err(e) => buf.extend(e.to_le_bytes()),
        Ok(v) => {
            let doc = std::str::from_utf8(s).unwrap();
            let de = DeTable::parse(doc).unwrap();
            let mut trace = Trace::default();
            trace.table(de.get_ref(), v.as_table().unwrap(), 0);
            buf.extend(((trace.count as i64 + 1) * 13).to_le_bytes());
            buf.extend(trace.data);
        }
    }
    buf
}

fn replay() {
    let mut input = Vec::new();
    let mut file = Vec::new();
    let mut index = String::new();
    for (i, (name, s)) in fixtures()
        .into_iter()
        .chain(boundaries())
        .chain(fuzz(256))
        .chain(corpus_fuzz(128))
        .enumerate()
    {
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
    std::fs::write(work.join("index.txt"), index).unwrap();
}
fn emit(i: usize, input: &[u8]) {
    println!(
        "@export_abi\npub fn test_bt_{i}() -> u32:\n\treturn bt_replay(b\"{}\")",
        literal(input)
    );
}
