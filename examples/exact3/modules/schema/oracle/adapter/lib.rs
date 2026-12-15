pub mod wire;
pub use schema_k::*;

pub fn call(f: impl Fn(&[u8], &mut [u8]) -> Result<i64, LaserError>, src: &[u8]) -> Result<String, String> {
    let mut dst = vec![0; src.len().max(128)];
    loop {
        let n = f(src, &mut dst).expect("K schema trap");
        match n {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            -2 => panic!("invalid schema input"),
            _ => {
                dst.truncate(if n < 0 { (-3 - n) as usize } else { n as usize });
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
