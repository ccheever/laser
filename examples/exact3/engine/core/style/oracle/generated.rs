// Build up to four declarations, then change one field, header,
// byte or length. Reuse the same stream for all three entry points.
use exact_core::{style_ir::StyleIr, CoreFault};
mod k {
    include!("native/unit.rs");
}
fn draw(seed: &mut u32) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed as usize
}
fn code<T>(result: &Result<T, CoreFault>) -> u32 {
    match result {
        Ok(_) => 0,
        Err(CoreFault::BudgetExceeded) => 19,
        Err(CoreFault::MalformedStyle) => 15,
        Err(e) => panic!("unexpected {e:?}"),
    }
}
fn compare(
    bytes: &[u8],
    limits: (usize, usize),
    rust: Result<StyleIr, CoreFault>,
    i: usize,
) -> bool {
    let (b, r) = limits;
    let mut dst = [0u32; 512];
    let expected = code(&rust);
    let status = k::core_sir_validate(bytes, b as u64, r as u64).unwrap();
    assert_eq!(status, expected, "case {i} {limits:?} {bytes:?}");
    let out = k::core_style_translate(false, &[], bytes, b as u64, r as u64, &mut dst).unwrap();
    assert_eq!(
        (out >> 32) as u32,
        expected,
        "case {i} {limits:?} {bytes:?}"
    );
    if let Ok(ir) = rust {
        let n = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let (rows, index) = dst[..out as usize].split_at(n * 11);
        let mut encoded = [0u8; 1024];
        let len = k::core_style_binary(rows, index, &mut encoded).unwrap();
        assert_eq!(
            &encoded[..len as usize],
            ir.encode().unwrap(),
            "case {i} {bytes:?}"
        );
        true
    } else {
        false
    }
}
fn main() {
    let input = std::fs::read("rules.bin").unwrap();
    let mut corpus = vec![];
    let mut rest = &input[..];
    while !rest.is_empty() {
        let n = u32::from_le_bytes(rest[16..20].try_into().unwrap()) as usize;
        let bytes = &rest[20..20 + n];
        let len = u16::from_le_bytes(bytes[12..14].try_into().unwrap()) as usize;
        corpus.push((&bytes[12..14 + len], &bytes[14 + len..]));
        rest = &rest[20 + n..];
    }
    let mut seed = 0x75ee_b04bu32;
    let mut accepted = [0usize; 3];
    let mut total = 0;
    let mut bytes = Vec::new();
    let mut subscriptions = Vec::new();
    let mut tags = [false; 256];
    for i in 0..1_048_576usize {
        bytes.clear();
        subscriptions.clear();
        let count = 1 + draw(&mut seed) % 4;
        bytes.extend(b"SIR1");
        bytes.extend((count as u32).to_le_bytes());
        bytes.extend([0; 4]);
        for j in 0..count {
            let at = bytes.len();
            let (rule, sub) = corpus[draw(&mut seed) % corpus.len()];
            bytes.extend(rule);
            bytes[at + 2..at + 4].copy_from_slice(&(j as u16).to_le_bytes());
            bytes[at + 4..at + 8].copy_from_slice(&(draw(&mut seed) as u32).to_le_bytes());
            for e in sub.chunks_exact(8) {
                subscriptions.push((u32::from_le_bytes(e[..4].try_into().unwrap()), j as u32));
            }
        }
        let index = bytes.len();
        subscriptions.sort_unstable();
        for &(key, j) in &subscriptions {
            bytes.extend(key.to_le_bytes());
            bytes.extend(j.to_le_bytes());
        }
        let len = bytes.len();
        bytes[8..12].copy_from_slice(&((len - 12) as u32).to_le_bytes());
        let next = draw(&mut seed);
        let byte = draw(&mut seed) as u8;
        match i % 16 {
            0 | 1 | 2 => {}
            3 => bytes[next % 12] = byte,
            4 => bytes.truncate(next % len),
            5 => {
                bytes.truncate(12 + next % (len - 12));
                let n = bytes.len() - 12;
                bytes[8..12].copy_from_slice(&(n as u32).to_le_bytes());
            }
            6 => bytes[22] = byte,
            7 => {
                let tag = (i / 16) % 256;
                tags[tag] = true;
                let pos = if bytes[22] & 8 == 0 { 23 } else { 27 };
                bytes[pos] = tag as u8;
            }
            8 => bytes[12 + next % 2] = byte,
            9 => bytes[20 + next % 2] = byte,
            10 if index < len => bytes[index + next % (len - index)] = byte,
            11 => bytes.push(byte),
            12 => bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes()),
            _ => bytes[12 + next % (len - 12)] ^= byte,
        }
        let limits = (
            if next & 4 == 0 {
                bytes.len().saturating_sub(1)
            } else {
                bytes.len()
            },
            if next & 8 == 0 { count - 1 } else { count },
        );
        accepted[0] +=
            compare(&bytes, (usize::MAX, usize::MAX), StyleIr::decode(&bytes), i) as usize;
        accepted[1] += compare(
            &bytes,
            limits,
            StyleIr::decode_bounded(&bytes, limits.0, limits.1),
            i,
        ) as usize;
        accepted[2] += compare(&bytes, (16384, 64), StyleIr::decode_sandboxed(&bytes), i) as usize;
        total += 1;
    }
    assert!(tags.iter().all(|&b| b));
    assert!(accepted.iter().all(|&a| a > 0 && a < total));
    println!(
        "{{\"inputs_per_entry\":{total},\"accepted\":{accepted:?},\"seed\":{}}}",
        0x75ee_b04bu32
    );
}
