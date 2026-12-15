// Replay the recorded sf_advance transcripts (oracle/advance.sh): from the
// frame words the host set, feed each recorded answer and require the same
// request, then the same final frame.
include!(concat!(env!("S"), "/cut/cut.rs"));
fn word(b: &mut &[u8]) -> u64 {
    let v = u64::from_le_bytes(b[..8].try_into().unwrap());
    *b = &b[8..];
    v
}
fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut b = data.as_slice();
    let (mut runs, mut calls) = (0, 0);
    while !b.is_empty() {
        let n = u32::from_le_bytes(b[..4].try_into().unwrap());
        b = &b[4..];
        let mut r = [0u64; 55];
        r[37] = word(&mut b);
        r[54] = word(&mut b);
        for i in 0..n {
            let mut a = [0u64; 8];
            for x in &mut a {
                *x = word(&mut b);
            }
            let want = u32::from_le_bytes(b[..4].try_into().unwrap());
            b = &b[4..];
            let op = sf_advance(&mut r, &a).unwrap();
            assert_eq!(op, want, "transcript {runs}, call {i}: request {op}, recorded {want}");
        }
        for (i, x) in r.iter().enumerate() {
            let want = word(&mut b);
            assert_eq!(*x, want, "transcript {runs}: final frame word {i} is {x}, recorded {want}");
        }
        runs += 1;
        calls += n;
    }
    println!("{runs} explore transcripts matched ({calls} sf_advance calls)");
}
