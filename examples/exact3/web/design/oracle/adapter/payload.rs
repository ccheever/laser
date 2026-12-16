// Borrow typed arguments. All JSON punctuation, escaping, object order,
// numbers and byte decoding are supplied by the K bindings.
use design as k;
use serde_json::Value;

pub(super) fn payload(mode: u8, text: &[u8], rows: &[u64]) -> Vec<u8> {
    let mut size = text.len() + rows.len() * 4 + 96;
    loop {
        let mut dst = vec![0; size];
        let mut scratch = vec![0; size];
        let mut tape = vec![0; size];
        let n = k::web_design_payload(mode, text, rows, &mut scratch, &mut tape, &mut dst).unwrap();
        if n != -1 {
            dst.truncate(usize::try_from(n).expect("invalid typed argument"));
            return dst;
        }
        // A bounded page needs at most six escaped bytes per input byte
        // and 32 bytes per scalar. The K tape uses one slot per byte.
        size *= 2;
    }
}

// The public Rust surface requires a Value. This sink only constructs
// Rust variants from resolved K events, including decoded string bytes.
pub(super) fn value(doc: &[u8]) -> Value {
    resolve(doc, Vec::new())
}

// A pre-existing Value is an argument, not a source document. Transport
// exact floats and subtrees outside the reader's depth budget as borrowed
// leaves. Null events consume loans in canonical traversal order. Only
// sites may contain nulls. The other table fields are strings or indices.
pub(super) fn resolve(doc: &[u8], leaves: Vec<Value>) -> Value {
    let borrowed = !leaves.is_empty();
    let mut leaves = leaves.into_iter();
    let mut state = [0; 135];
    let mut text = vec![0; doc.len()];
    let mut frames: Vec<(Value, String)> = Vec::new();
    let mut root = None;
    loop {
        let event = k::web_design_event(doc, &mut state, &mut text).unwrap();
        let bits = u64::from(state[5]) | u64::from(state[6]) << 32;
        let string = || String::from_utf8(text[..state[5] as usize].to_vec()).unwrap();
        let node = match event {
            0 => {
                assert!(leaves.next().is_none());
                return root.unwrap();
            }
            1 | 3 => {
                frames.push((
                    if event == 1 {
                        Value::Array(Vec::new())
                    } else {
                        Value::Object(Default::default())
                    },
                    String::new(),
                ));
                continue;
            }
            2 | 4 => frames.pop().unwrap().0,
            5 => {
                frames.last_mut().unwrap().1 = string();
                continue;
            }
            6 => Value::String(string()),
            7 if borrowed => leaves.next().unwrap(),
            7 => Value::Null,
            8 | 12 => Value::Bool(event == 8),
            9 => Value::from(bits),
            10 => Value::from(bits as i64),
            11 => Value::from(f64::from_bits(bits)),
            code => panic!("K Value event {code} at {}", state[0]),
        };
        match frames.last_mut() {
            Some((Value::Array(items), _)) => items.push(node),
            Some((Value::Object(map), key)) => {
                map.insert(std::mem::take(key), node);
            }
            None => root = Some(node),
            _ => unreachable!(),
        }
    }
}

#[derive(Default)]
pub(super) struct Loan {
    pub(super) text: Vec<u8>,
    pub(super) rows: Vec<u64>,
    pub(super) leaves: Vec<Value>,
}
impl Loan {
    pub(super) fn string(&mut self, tag: u64, s: &str) {
        self.rows.extend([tag, s.len() as u64]);
        self.text.extend_from_slice(s.as_bytes());
    }
    fn visit(&mut self, v: &Value, depth: usize) {
        if depth >= 120 || (v.is_f64() && !exact_quarter(v)) || v.is_null() {
            self.leaves.push(v.clone());
            self.rows.extend([7, 0]);
            return;
        }
        match v {
            Value::Null => self.rows.extend([7, 0]),
            Value::Bool(b) => self.rows.extend([if *b { 8 } else { 12 }, 0]),
            Value::String(s) => self.string(6, s),
            Value::Number(n) => {
                self.rows.extend(if let Some(u) = n.as_u64() {
                    [9, u]
                } else if let Some(i) = n.as_i64() {
                    [10, i as u64]
                } else {
                    [11, n.as_f64().unwrap().to_bits()]
                });
            }
            Value::Array(v) => self.items(v, depth + 1),
            Value::Object(v) => {
                self.rows.extend([3, 0]);
                for (key, item) in v {
                    self.string(5, key);
                    self.visit(item, depth + 1);
                }
                self.rows.extend([4, 0]);
            }
        }
    }
    pub(super) fn array(&mut self, items: &[Value]) {
        self.items(items, 1);
    }
    fn items(&mut self, items: &[Value], depth: usize) {
        self.rows.extend([1, 0]);
        for item in items {
            self.visit(item, depth);
        }
        self.rows.extend([2, 0]);
    }
    pub(super) fn render(&self, kind: u8) -> Vec<u8> {
        payload(kind, &self.text, &self.rows)
    }
}
pub(super) fn timing(mode: u8, counts: &[u64]) -> Value {
    value(&payload(mode, &[], counts))
}

// These exact binary fractions also survive decimal conversion through
// the shared reader. Other pre-existing floats must retain their bits.
fn exact_quarter(v: &Value) -> bool {
    let n = v.as_f64().unwrap();
    n.abs() <= 1.0 && (n * 4.0).fract() == 0.0
}

// Bound each document before building a byte tape. Count the worst
// case number of input bytes and tags, without first packing a large tree.
pub(super) fn fits(v: &Value, left: &mut usize, depth: usize) -> bool {
    let mut charge = |n: usize| {
        if n > *left {
            return false;
        }
        *left -= n;
        true
    };
    if !charge(32) {
        return false;
    }
    if depth >= 120 {
        return true;
    }
    match v {
        Value::String(s) => charge(s.len()),
        Value::Array(a) => a.iter().all(|v| fits(v, left, depth + 1)),
        Value::Object(o) => o.iter().all(|(k, v)| {
            if k.len() > *left {
                return false;
            }
            *left -= k.len();
            fits(v, left, depth + 1)
        }),
        _ => true,
    }
}

pub(super) fn string(mut s: &str, limit: usize) -> String {
    let mut out = String::with_capacity(s.len());
    loop {
        let end = s.floor_char_boundary(s.len().min(limit));
        let (page, rest) = s.split_at(end);
        let Value::String(decoded) = value(&payload(0, page.as_bytes(), &[])) else {
            unreachable!()
        };
        out.push_str(&decoded);
        if rest.is_empty() {
            return out;
        }
        s = rest;
    }
}

pub(super) fn paged(v: &Value, limit: usize, depth: usize) -> Value {
    if depth >= 120 {
        return v.clone();
    }
    match v {
        Value::String(s) => Value::String(string(s, limit)),
        Value::Array(a) => Value::Array(a.iter().map(|v| paged(v, limit, depth + 1)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, v)| (string(k, limit), paged(v, limit, depth + 1)))
                .collect(),
        ),
        _ => {
            let mut loan = Loan::default();
            loan.visit(v, depth);
            resolve(&loan.render(3), loan.leaves)
        }
    }
}
