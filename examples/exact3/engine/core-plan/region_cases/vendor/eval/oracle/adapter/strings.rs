use super::{k, output};
use std::cmp::Ordering;
#[derive(PartialEq, Eq, Debug)]
pub struct TooLong;
pub fn order(a: &str, b: &str) -> Ordering {
    k::ce_order(a.as_bytes(), b.as_bytes()).unwrap().cmp(&0)
}
pub fn index_of(a: &str, b: &str) -> f64 {
    k::ce_index_of(a.as_bytes(), b.as_bytes()).unwrap() as f64
}
pub fn pieces(a: &str, b: &str) -> usize {
    k::ce_pieces(a.as_bytes(), b.as_bytes()).unwrap() as usize
}
pub fn split(a: &str, b: &str) -> Vec<String> {
    let mut ends = vec![0; pieces(a, b)];
    let mut out = vec![0; a.len() * 3];
    assert_eq!(
        k::ce_split(a.as_bytes(), b.as_bytes(), &mut out, &mut ends).unwrap() as usize,
        ends.len()
    );
    let mut left = 0;
    ends.into_iter()
        .map(|n| {
            let piece = String::from_utf8(out[left..n as usize].to_vec()).unwrap();
            left = n as usize;
            piece
        })
        .collect()
}
pub fn slice(a: &str, x: f64, y: f64) -> String {
    output(|dst| k::ce_slice(a.as_bytes(), x, y, dst).unwrap()).unwrap()
}
pub fn replace_all(a: &str, b: &str, c: &str, l: usize) -> Result<String, TooLong> {
    output(|dst| {
        k::ce_replace_all(a.as_bytes(), b.as_bytes(), c.as_bytes(), l as u64, dst).unwrap()
    })
    .map_err(|_| TooLong)
}
pub fn escape_html(a: &str, l: usize) -> Result<Option<String>, TooLong> {
    match output(|dst| k::ce_escape(a.as_bytes(), l as u64, dst).unwrap()) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e == u32::MAX - 3 => Ok(None),
        Err(_) => Err(TooLong),
    }
}
