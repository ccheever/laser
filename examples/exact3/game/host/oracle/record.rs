use super::*;
use std::fmt::Write;
pub fn compare() {
    let mut seed = 879;
    let text = "abcd".repeat(16385);
    for _ in 0..100 {
        let mut ops = vec![];
        let mut trace = vec![];
        let mut data = vec![];
        let mut out = String::new();
        let mut r = Record::default();
        for i in 0..40 {
            let k = (next(&mut seed) >> 32) as u32 % 4;
            let length = match i {
                0 => 65536,
                1 => 65537,
                _ => next(&mut seed) as u32 % 513,
            };
            let op = next(&mut seed) as u32 % 8;
            ops.extend([k, length, op]);
            if op == 1 {
                r.whole();
            }
            let result = r.write(k, "label", &mut out, |w| {
                w.write_str(&text[..length as usize])?;
                if op == 2 {
                    Err(std::fmt::Error)
                } else {
                    Ok(())
                }
            });
            trace.push(match result {
                Err(e) => {
                    assert_eq!(e.0, "label exceeds the record bound; shorten its value");
                    u64::MAX
                }
                Ok(s) => s.unwrap_or(0),
            });
            trace.push(out.len() as u64);
            data.extend_from_slice(out.as_bytes());
        }
        let mut actual = vec![0; trace.len()];
        let mut bytes = vec![0; data.len()];
        assert_eq!(
            ffi::gh_publications(text.as_bytes(), &ops, &mut actual, &mut bytes).unwrap() as usize,
            data.len()
        );
        assert_eq!(trace, actual);
        assert!(bytes == data);
    }
    for i in 0..2048 {
        let mut bytes: Vec<u8> = (0..i % 69).map(|_| next(&mut seed) as u8).collect();
        let mut other = bytes.clone();
        let f = [
            Format::Rgba8Unorm,
            Format::Bgra8Unorm,
            Format::Bgra8UnormSrgb,
        ][i % 3];
        let ok = rgba_readback(f, &mut bytes).is_ok();
        assert_eq!(ffi::gh_rgba_readback(f as u32, &mut other).unwrap(), ok);
        assert_eq!(bytes, other);
    }
    println!("4000 record attempts and 2048 readbacks");
}
