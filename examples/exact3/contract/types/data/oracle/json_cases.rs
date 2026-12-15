use super::{JsonParser, JsonVal};
use contract_syntax::Span;
fn put_text(out: &mut Vec<u8>, s: &str) {
    out.extend((s.len() as u32).to_le_bytes());
    out.extend(s.as_bytes())
}
fn encode(v: &JsonVal, out: &mut Vec<u8>) {
    match v {
        JsonVal::Null => out.push(0),
        JsonVal::Bool(b) => out.push(1 + *b as u8),
        JsonVal::Num(x) => {
            out.push(3);
            out.extend(x.to_le_bytes())
        }
        JsonVal::Str(s) => {
            out.push(4);
            put_text(out, s)
        }
        JsonVal::Arr(_) | JsonVal::Obj(_) => {
            let start = out.len();
            out.push(if matches!(v, JsonVal::Arr(_)) { 5 } else { 6 });
            out.extend([0; 8]);
            let count = match v {
                JsonVal::Arr(items) => {
                    for item in items {
                        encode(item, out)
                    }
                    items.len()
                }
                JsonVal::Obj(items) => {
                    for (key, item) in items {
                        put_text(out, key);
                        encode(item, out)
                    }
                    items.len()
                }
                _ => unreachable!(),
            };
            let size = (out.len() - start) as u32;
            out[start + 1..start + 5].copy_from_slice(&size.to_le_bytes());
            out[start + 5..start + 9].copy_from_slice(&(count as u32).to_le_bytes());
        }
    }
}
pub fn answer(text: &str, path: &str) -> (u32, Vec<u8>) {
    let site = Span::at(21, 1, 9, 42);
    match JsonParser::new(text, path, site).parse_root() {
        Ok(value) => {
            let mut out = vec![];
            encode(&value, &mut out);
            (0, out)
        }
        Err(e) => {
            assert_eq!(e.span, site);
            let code = match e.id {
                "data-invalid-json" => 1,
                "data-duplicate-key" => 2,
                "data-too-deep" => 3,
                "data-type-mismatch" => 4,
                _ => panic!("{e:?}"),
            };
            (code, e.message.into_bytes())
        }
    }
}
