//! Representation-only conversions for borrowed plan and Value arguments.
use exact_plan::Plan;
use serde_json::Value;

pub type Table = (Vec<u32>, Vec<u8>);
// A capacity estimate can exceed the binding even when the actual
// encoded prefix fits. Only the estimate saturates, never an input offset.
pub fn digest_capacity(bytes: usize, extra: usize, padding: usize) -> usize {
    bytes
        .saturating_add(extra)
        .saturating_add(padding)
        .min(u32::MAX as usize)
}
pub fn grow(n: usize) -> usize {
    let next = n.saturating_mul(2).min(u32::MAX as usize);
    assert!(next > n, "K loan length exhausted");
    next
}
pub fn offset(n: usize) -> u32 {
    u32::try_from(n).expect("K loan length")
}
pub fn plan(p: &Plan) -> Table {
    let mut words = vec![0u32; 8];
    let mut bytes = Vec::new();
    words[0] = offset(words.len());
    for name in p.strings.iter() {
        let start = offset(bytes.len());
        bytes.extend(name.as_bytes());
        words.extend([start, offset(bytes.len())]);
    }
    words[1] = offset(words.len());
    for ty in &p.types {
        words.extend([
            ty.kind as u32,
            ty.elem.map_or(u32::MAX, |e| e.0),
            ty.fields.start,
            ty.fields.len,
            ty.name.0,
        ]);
    }
    words[2] = offset(words.len());
    for f in &p.fields {
        words.extend([f.name.0, f.ty.0]);
    }
    words[3] = offset(words.len());
    for f in &p.params {
        words.extend([f.name.0, f.ty.0]);
    }
    words[4] = offset(words.len());
    for a in &p.actions {
        words.extend([a.params.start, a.params.len]);
    }
    words[5] = offset(words.len());
    for d in &p.derives {
        words.push(d.ty.0);
    }
    words[6] = offset(words.len());
    for t in &p.tools {
        words.extend([
            t.name.0,
            t.consequence.0,
            t.additive as u32,
            t.idempotent as u32,
            t.closed as u32,
            t.description.0,
            t.action.0,
            t.returns.map_or(u32::MAX, |d| d.0),
            t.fails.map_or(u32::MAX, |d| d.0),
            t.available.map_or(u32::MAX, |d| d.0),
            t.face.0,
        ]);
    }
    words[7] = offset(words.len());
    (words, bytes)
}

pub fn pack(v: &Value) -> Table {
    pack_with(v, |data, s| data.extend_from_slice(s.as_bytes()))
}

fn pack_with(v: &Value, mut text: impl FnMut(&mut Vec<u8>, &str)) -> Table {
    let mut rows = Vec::<u32>::new();
    let mut data = Vec::new();
    let mut pending = vec![(Some(v), "", 0usize)];
    while let Some((element, key, parent)) = pending.pop() {
        let Some(value) = element else {
            rows[parent + 5] = offset(rows.len());
            continue;
        };
        let at = rows.len();
        let k0 = offset(data.len());
        text(&mut data, key);
        let k1 = offset(data.len());
        let (tag, bits) = match value {
            Value::Null => (0, 0),
            Value::Bool(v) => (u32::from(*v) + 1, 0),
            Value::Number(n) => {
                if let Some(u) = n.as_u64() {
                    (3, u)
                } else if let Some(i) = n.as_i64() {
                    (4, i as u64)
                } else {
                    (5, n.as_f64().unwrap().to_bits())
                }
            }
            Value::String(s) => {
                text(&mut data, s);
                (6, k1 as u64 | (offset(data.len()) as u64) << 32)
            }
            Value::Array(children) => {
                pending.push((None, "", at));
                pending.extend(children.iter().rev().map(|v| (Some(v), "", at)));
                (7, 0)
            }
            Value::Object(map) => {
                pending.push((None, "", at));
                pending.extend(map.iter().rev().map(|(k, v)| (Some(v), k.as_str(), at)));
                (8, 0)
            }
        };
        rows.extend([
            tag,
            k0,
            k1,
            bits as u32,
            (bits >> 32) as u32,
            offset(at + 6),
        ]);
    }
    (rows, data)
}

// K has already chosen the shape, exact field names and scalar variants.
// This only moves the published tree into the original return layout.
pub fn unpack(rows: &[u32], data: &[u8]) -> Value {
    unpack_with(rows, |slot| {
        std::str::from_utf8(span(rows, data, slot))
            .unwrap()
            .to_owned()
    })
}

fn span<'a>(rows: &[u32], data: &'a [u8], slot: usize) -> &'a [u8] {
    &data[rows[slot] as usize..rows[slot + 1] as usize]
}

fn unpack_with(rows: &[u32], mut string: impl FnMut(usize) -> String) -> Value {
    let mut built = vec![Value::Null; rows.len() / 6];
    for at in (0..rows.len()).step_by(6).rev() {
        let tag = rows[at];
        let low = rows[at + 3];
        let high = rows[at + 4];
        let bits = low as u64 | (high as u64) << 32;
        built[at / 6] = match tag {
            0 => Value::Null,
            1 | 2 => Value::Bool(tag == 2),
            3 => Value::from(bits),
            4 => Value::from(bits as i64),
            5 => Value::from(f64::from_bits(bits)),
            6 => Value::String(string(at + 3)),
            7 | 8 => {
                let mut children = Vec::new();
                let mut map = serde_json::Map::new();
                let mut i = at + 6;
                while i < rows[at + 5] as usize {
                    let child = built[i / 6].take();
                    if tag == 7 {
                        children.push(child)
                    } else {
                        map.insert(string(i + 1), child);
                    }
                    i = rows[i + 5] as usize;
                }
                if tag == 7 {
                    Value::Array(children)
                } else {
                    Value::Object(map)
                }
            }
            _ => unreachable!(),
        };
    }
    built[0].take()
}

// Columns used by the plan-analysis scans ABI. Preserve the bytecode
// and unresolved derive references exactly as they are in Plan.
pub fn scan_columns(p: &Plan) -> Vec<u8> {
    fn column(b: &mut Vec<u8>, slot: usize, len: usize) {
        let start = offset(b.len());
        b[4 * slot..4 * slot + 4].copy_from_slice(&start.to_le_bytes());
        b.extend(offset(len).to_le_bytes());
    }
    let mut b = vec![0; 96];
    column(&mut b, 6, p.derives.len());
    for r in &p.derives {
        for v in [r.body.offset, r.body.len, r.unsettled as u32] {
            b.extend(v.to_le_bytes());
        }
    }
    column(&mut b, 7, p.actions.len());
    for r in &p.actions {
        for v in [r.body.offset, r.body.len, r.writes.start, r.writes.len] {
            b.extend(v.to_le_bytes());
        }
    }
    column(&mut b, 16, p.tools.len());
    for r in &p.tools {
        b.extend(r.action.0.to_le_bytes());
    }
    column(&mut b, 17, p.code.len());
    b.extend(p.code.iter());
    let size = offset(b.len());
    b[88..92].copy_from_slice(&size.to_le_bytes());
    b
}

// Preserve all tuple ordinals, numeric bits and container extents on every
// call. The logical input cursor can cross u32::MAX. Only a single page's
// byte offsets enter K. Stop on a character boundary, even inside a key.
fn page(input: &Value, start: u64, limit: usize) -> (Table, u64) {
    let mut pos = 0u64;
    let mut room = limit;
    let table = pack_with(input, |data, s| {
        let end = pos + s.len() as u64;
        if end > start && room != 0 {
            let from = start.saturating_sub(pos) as usize;
            let part = &s[from..];
            let n = part.floor_char_boundary(room.min(part.len()));
            data.extend_from_slice(&part.as_bytes()[..n]);
            room = if n == part.len() { room - n } else { 0 };
        }
        pos = end;
    });
    (table, pos)
}

// A record conversion preserves input strings and emits some constant
// keys. Obtain those constants from K with all caller text empty. The
// Rust side never needs the schema, key names or source-to-result map.
pub fn record_pages(input: &Value, limit: usize, convert: impl Fn(Table) -> Table) -> Value {
    assert!(limit >= 4 && limit <= u32::MAX as usize);
    let (first, total) = page(input, 0, limit);
    if first.1.len() as u64 == total {
        let (rows, data) = convert(first);
        return unpack(&rows, &data);
    }
    let (layout, constants) = convert(page(input, 0, 0).0);
    let mut parts = vec![Vec::new(); layout.len() / 3];
    let mut pos = 0u64;
    let mut current = first;
    loop {
        assert!(!current.1.is_empty());
        pos += current.1.len() as u64;
        let (rows, data) = convert(current);
        assert_eq!(rows.len(), layout.len());
        for at in (0..rows.len()).step_by(6) {
            assert_eq!(rows[at], layout[at]);
            assert_eq!(rows[at + 5], layout[at + 5]);
            let mut append = |slot: usize| {
                let fixed = span(&layout, &constants, slot);
                let bytes = span(&rows, &data, slot);
                if fixed.is_empty() {
                    parts[slot / 3].extend_from_slice(bytes);
                } else {
                    assert_eq!(fixed, bytes);
                }
            };
            append(at + 1);
            if rows[at] == 6 {
                append(at + 3);
            }
        }
        if pos == total {
            break;
        }
        current = page(input, pos, limit).0;
    }
    unpack_with(&layout, |slot| {
        let fixed = span(&layout, &constants, slot);
        if fixed.is_empty() {
            String::from_utf8(std::mem::take(&mut parts[slot / 3])).unwrap()
        } else {
            std::str::from_utf8(fixed).unwrap().to_owned()
        }
    })
}
