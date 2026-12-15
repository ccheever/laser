pub mod wire;
pub use schema_k::*;

pub fn call(f: impl Fn(&[u8], &mut [u8]) -> Result<i64, LaserError>, src: &[u8]) -> Result<String, String> {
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
                let text = String::from_utf8(dst).unwrap();
                return if n < 0 { Err(text) } else { Ok(text) };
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
