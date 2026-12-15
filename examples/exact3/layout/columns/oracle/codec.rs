// Appended to a disposable upstream lib.rs to use its private cut module.
use columns_codec as k;

fn compare(data: &[u8]) -> bool {
    let mut fields = vec![0xaaaa_aaaa; data.len() / 4];
    let mut out = vec![0x55; data.len()];
    let status = k::lc_codec(data, &mut fields, &mut out);
    let Some(value) = cut::Resume::from_bytes(data) else {
        assert!(matches!(status, Ok(0)), "{data:?} {status:?}");
        return false;
    };
    assert!(matches!(status, Ok(1)), "{data:?} {status:?}");
    let expected = value.to_bytes();
    assert!(expected == out, "encoding {data:?}");
    assert!(fields.iter().flat_map(|w| w.to_le_bytes()).eq(expected),
            "decoded fields {data:?}");
    true
}

fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}

fn main() {
    let mut seed = 0x7ea1_52ed;
    let (mut accepted, mut refused) = (0, 0);
    for i in 0..1_048_576 {
        let open = match i % 65536 {
            0 => 4096,
            1..=64 => i % 65536,
            _ => next(&mut seed) as usize % 9,
        };
        let mut data = Vec::with_capacity(28 + 12 * open);
        for j in 0..7 + 3 * open {
            let random = next(&mut seed);
            let word = match j {
                2 if i % 3 == 0 => 0,
                2 if i % 3 == 1 => (i / 3 % 256) as u32,
                6 if i % 3 == 1 => (i / (3 * 256) % 256) as u32,
                1 if i % 8 == 1 => 0x8000_0000,
                _ if i % 97 == 0 => u32::MAX,
                _ if i % 97 == 1 => 0,
                _ => random,
            };
            data.extend(word.to_le_bytes());
        }
        assert!(compare(&data));
        accepted += 1;
        let length = if i % 2 == 0 { (i / 2) % 28 } else { data.len() - 1 - i % 11 };
        assert!(!compare(&data[..length]));
        refused += 1;
    }
    println!("{accepted} {refused}");
}
