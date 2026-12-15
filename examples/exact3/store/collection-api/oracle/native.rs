use super::ffi;
pub fn run() {
    let v = std::fs::read(concat!(env!("S"), "/vectors")).unwrap();
    let mut at = 0;
    let mut h = vec![0; 1500000];
    let mut dst = vec![0; 262144];
    let mut count = 0;
    while at < v.len() {
        let op = v[at];
        let word =
            |i: usize| u32::from_le_bytes(v[at + i..at + i + 4].try_into().unwrap()) as usize;
        let mut end = at + 13 + word(1) + word(9);
        if op <= 32 || (40..=62).contains(&op) {
            while end < v.len() && matches!((op, v[end]), (50, 51 | 52) | (40, 41..=47)) {
                let b = &v[end..];
                end += 13
                    + u32::from_le_bytes(b[1..5].try_into().unwrap()) as usize
                    + u32::from_le_bytes(b[9..13].try_into().unwrap()) as usize;
                count += 1;
            }
            let result = ffi::ca_replay(&v[at..end], &mut h, &mut dst);
            assert_eq!(
                result,
                Ok(0),
                "vector {count} at {at}, op {op} expected {} length {} status {:?} data {:?}",
                word(5),
                word(9),
                &h[..8],
                &v[at + 13..(at + 150).min(end)]
            );
            count += 1;
        }
        at = end;
    }
    println!("{count} native vectors");
}
