use super::{Manifest, words_abi};
use serde_json::Value;

type Rows = Vec<(String, u16)>;

fn string(dst: &mut Vec<u8>, tag: u8, s: &str) {
    dst.push(tag);
    dst.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
    dst.extend_from_slice(s.as_bytes());
}

// Iterative, lossless transport of an already materialized argument.
// No manifest lookups or JSON rendering. Strings remain unescaped.
pub(super) fn argument(root: &Value) -> Vec<u8> {
    enum Part<'a> { Item(&'a Value), Key(&'a str), End(u8) }
    use Part::*;
    let mut wire = Vec::new();
    let mut stack = vec![Item(root)];
    while let Some(part) = stack.pop() {
        match part {
            Key(k) => string(&mut wire, 5, k),
            End(tag) => wire.push(tag),
            Item(Value::Array(a)) => {
                wire.push(1);
                stack.push(End(2));
                stack.extend(a.iter().rev().map(Item));
            }
            Item(Value::Object(m)) => {
                wire.push(3);
                stack.push(End(4));
                for (k, v) in m.iter().rev() {
                    stack.push(Item(v));
                    stack.push(Key(k));
                }
            }
            Item(Value::String(s)) => string(&mut wire, 6, s),
            Item(Value::Null) => wire.push(7),
            Item(Value::Bool(v)) => wire.push(if *v {8} else {12}),
            Item(Value::Number(n)) => {
                let (tag,bits) = if let Some(x)=n.as_u64() { (9,x) }
                    else if let Some(x)=n.as_i64() { (10,x as u64) }
                    else { (11,n.as_f64().unwrap().to_bits()) };
                wire.push(tag);
                wire.extend_from_slice(&bits.to_le_bytes());
            }
        }
    }
    wire
}

fn grow<T: Default + Copy>(v: &mut Vec<T>) {
    let cap = v.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(cap > v.len(), "native result exceeds a single ABI loan");
    v.resize(cap, T::default());
}

pub(super) fn project(m: &Manifest, mode: u32, platform: &str) -> Result<Rows, String> {
    let wire = argument(&m.json);
    let mut rows = vec![0; 24];
    let mut detail = vec![0; 256];
    let mut message = vec![0; 256];
    let count = loop {
        match words_abi::cli_native_manifest(
            mode, &wire, platform.as_bytes(), &mut rows, &mut detail, &mut message,
        ).unwrap() {
            -1 => { grow(&mut message); grow(&mut detail); }
            -4 => grow(&mut rows),
            n if n <= -10 => {
                message.truncate((-10-n) as usize);
                return Err(String::from_utf8(message).unwrap());
            }
            n => break usize::try_from(n).expect("invalid native argument transport"),
        }
    };
    Ok(rows[..count*3].chunks_exact(3).map(|r| {
        let a=r[0] as usize;
        (String::from_utf8(wire[a..a+r[1] as usize].to_vec()).unwrap(),r[2] as u16)
    }).collect())
}

pub(super) fn names(m: &Manifest, mode: u32, platform: &str) -> Result<Vec<String>, String> {
    Ok(project(m,mode,platform)?.into_iter().map(|(word,_)| word).collect())
}
