// Temporary projection while the validator still consumes JsonVal.
struct JsonParser<'a> {
    text: &'a str,
    path: &'a str,
    site: Span,
}
impl<'a> JsonParser<'a> {
    fn new(text: &'a str, path: &'a str, site: Span) -> Self {
        Self { text, path, site }
    }
    fn parse_root(&mut self) -> Result<JsonVal, TypeError> {
        use crate::dt::{ask, k};
        let (status, bytes) = ask(
            k::ct_data_json,
            &[],
            self.text.as_bytes(),
            self.path,
            "",
            &[],
        );
        let id = match status {
            0 => {
                let mut view = bytes.as_slice();
                let value = project(&mut view);
                assert!(view.is_empty());
                return Ok(value);
            }
            1 => "data-invalid-json",
            2 => "data-duplicate-key",
            3 => "data-too-deep",
            4 => "data-type-mismatch",
            _ => panic!("bad K status {status}"),
        };
        err(id, String::from_utf8(bytes).unwrap(), self.site)
    }
}
fn project(v: &mut &[u8]) -> JsonVal {
    fn take<'a>(v: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (a, b) = v.split_at(n);
        *v = b;
        a
    }
    fn word(v: &mut &[u8]) -> usize {
        u32::from_le_bytes(take(v, 4).try_into().unwrap()) as usize
    }
    fn string(v: &mut &[u8]) -> String {
        let n = word(v);
        String::from_utf8(take(v, n).to_vec()).unwrap()
    }
    match take(v, 1)[0] {
        0 => JsonVal::Null,
        1 => JsonVal::Bool(false),
        2 => JsonVal::Bool(true),
        3 => JsonVal::Num(f64::from_le_bytes(take(v, 8).try_into().unwrap())),
        4 => JsonVal::Str(string(v)),
        5 => {
            word(v);
            let n = word(v);
            JsonVal::Arr((0..n).map(|_| project(v)).collect())
        }
        6 => {
            word(v);
            let n = word(v);
            JsonVal::Obj((0..n).map(|_| (string(v), project(v))).collect())
        }
        _ => unreachable!(),
    }
}
