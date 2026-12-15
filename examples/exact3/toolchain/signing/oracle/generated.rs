use super::{check, fixture, format, json, line, HEADER};
pub fn run() {
    let seed = 0x7369676e63707401u64;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let sig = line(0x11, 0x83);
    let mut ok = 0;
    let mut c = fixture();
    for i in 0..1_000_000 {
        c.root_version = next();
        c.targets_seq = next();
        c.timestamp_seq_floor = next();
        c.time_floor = next();
        c.root_sha256 = [next() as u8; 32];
        c.targets_sha256 = [next() as u8; 32];
        c.timestamp_sha256 = if i % 2 == 0 {
            Some([next() as u8; 32])
        } else {
            None
        };
        let payload = format(HEADER, &c, false);
        let mut bytes = format!("{payload}\n---\n{sig}").into_bytes();
        let pos = next() as usize % bytes.len();
        match i % 10 {
            0 => (),
            1 => bytes.truncate(pos),
            2 => {
                bytes.remove(pos);
            }
            3 => bytes.insert(pos, next() as u8),
            4 => bytes.extend_from_slice(b"\n"),
            5 => bytes.extend_from_slice(b"\n\n"),
            6 => bytes[pos] = b' ',
            7 => bytes[pos] = b'0',
            8 => bytes[pos] = b'\n',
            _ => bytes[pos] = next() as u8,
        }
        ok += check(HEADER, &bytes, false) as usize;
    }
    assert!(ok > 0 && ok < 1_000_000);
    println!(
        "{}",
        json!({"kind":"format","seed":seed,"ok":1_000_000,"refused":0})
    );
    println!(
        "{}",
        json!({"kind":"parse","seed":seed,"ok":ok,"refused":1_000_000-ok})
    );
}
