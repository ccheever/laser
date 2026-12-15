use super::{digest_case, hex_case, json, mode_case, modes, path_case, Target};
pub fn run() {
    let seed = 0x746f6f6c7061636bu64;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let bits = modes();
    let alphabet = b"0123456789abcdefABCDEF./:\0\\_ xyz";
    let mut hits = [0; 4];
    let mut bytes = [0; 129];
    for i in 0..1_000_000 {
        let n = next() as usize % bytes.len();
        for byte in &mut bytes[..n] {
            *byte = next() as u8;
        }
        digest_case(&bytes[..n], false);
        hits[3] += 1;
        let choices = if i % 3 == 0 { 16 } else { alphabet.len() };
        for byte in &mut bytes[..n] {
            *byte = alphabet[*byte as usize % choices];
        }
        let s = std::str::from_utf8(&bytes[..n]).unwrap();
        hits[0] += path_case(s, false) as usize;
        hits[1] += hex_case(s, n + usize::from(i % 5 == 1), false) as usize;
        let suffix = ["", ".exe", ".EXe", ".ex", ".eax", "/eXe", ".exe/"][next() as usize % 7];
        hits[2] += mode_case(
            &format!("{s}{suffix}"),
            Target::ALL[next() as usize % 4].tag(),
            &bits[next() as usize % bits.len()],
            false,
        ) as usize;
    }
    for (kind, ok) in ["path", "hex", "mode", "digest"].into_iter().zip(hits) {
        assert!(ok > 0 && (kind == "digest" || ok < 1_000_000));
        println!(
            "{}",
            json!({"kind":kind,"seed":seed,"ok":ok,"refused":1_000_000-ok})
        );
    }
}
