pub mod wire;
pub use schema_k::*;

pub fn call(f: impl Fn(&[u8], &mut [u8]) -> Result<i64, LaserError>, src: &[u8]) -> Result<String, String> {
    transfer(f,src).map(|dst| String::from_utf8(dst).unwrap())
}

// Pascal casing is local to the current and preceding scalar. Overlap
// adjacent loans by one UTF-8 scalar and ask K how many bytes it emitted
// for that overlap. Neither classification nor conversion lives here.
pub fn slug_parts(s: &str) -> String {
    const PART: usize = 64 * 1024;
    if s.len() <= PART {
        return call(ms_pascal_slug, s.as_bytes()).unwrap();
    }
    let mut out = String::new();
    let mut end = 0;
    while end < s.len() {
        let start = s[..end].char_indices().next_back().map_or(0, |(i, _)| i);
        let next = s.floor_char_boundary(start.saturating_add(PART).min(s.len()));
        let prefix = call(ms_pascal_slug, s[start..end].as_bytes()).unwrap();
        let chunk = call(ms_pascal_slug, s[start..next].as_bytes()).unwrap();
        out.push_str(&chunk[prefix.len()..]);
        end = next;
    }
    out
}

pub fn transfer(f: impl Fn(&[u8], &mut [u8]) -> Result<i64, LaserError>, src: &[u8]) -> Result<Vec<u8>, String> {
    u32::try_from(src.len()).expect("schema input exceeds ABI");
    let mut dst = vec![0; src.len().max(128)];
    loop {
        let n = f(src, &mut dst).expect("K schema trap");
        match n {
            -1 => {
                let previous = u32::try_from(dst.len()).unwrap();
                let next = previous.saturating_mul(2);
                assert!(next > previous, "schema output exceeds ABI");
                dst.resize(usize::try_from(next).unwrap(), 0);
            }
            -2 => panic!("invalid schema input"),
            _ => {
                let written = usize::try_from(if n < 0 { -3 - n } else { n }).unwrap();
                assert!(written <= dst.len(), "invalid K result length");
                dst.truncate(written);
                return if n < 0 { Err(String::from_utf8(dst).unwrap()) } else { Ok(dst) };
            }
        }
    }
}

pub mod rows;
pub use rows::Loan;
pub fn index(answer: Result<String, String>) -> Option<usize> {
    answer.ok().map(|v| v.parse().unwrap())
}

pub fn fields(mut text:&str) -> Vec<String> {
    let mut rows=Vec::new();
    while !text.is_empty() {
        let n=usize::from_str_radix(&text[..8],16).unwrap();
        rows.push(text[8..8+n].to_string());
        text=&text[8+n..];
    }
    rows
}

// One complete K row. Lending these bytes never re-encodes its fields.
pub struct Lease(pub Vec<u8>);
impl Loan for Lease {
    fn lend(&self, b: &mut Vec<u8>) { b.extend_from_slice(&self.0); }
}
impl Lease {
    pub fn unpack<T: rows::Take>(self) -> T {
        assert!(std::env::var_os("SCHEMA_REQUIRE_LEASE").is_none(), "resolver reconstructed a Rust payload");
        let mut src = self.0.as_slice();
        let value = T::take(&mut src);
        assert!(src.is_empty());
        value
    }
}
pub fn lease(tag: u8, text: &str) -> Lease {
    let mut frame = vec![tag];
    frame.extend_from_slice(text.as_bytes());
    Lease(transfer(|s,dst| ms_materialize(s, &mut vec![0;dst.len()], dst), &frame).unwrap())
}

pub fn materialize<T: rows::Take>(tag: u8, text: &str) -> T {
    lease(tag,text).unpack()
}
