include!(env!("SYMBOL_BINDINGS"));
use std::fs;

const CODEC: &[u8] = b"exact_plan9generated";
const SELECTED: &[u8] = b"exact_plan10collection";

fn witness(bytes: &[u8]) -> u32 {
    let Ok(symbols) = std::str::from_utf8(bytes) else {
        return 3;
    };
    if !symbols.contains("exact_plan9generated") {
        return 2;
    }
    u32::from(symbols.contains("exact_plan10collection"))
}

fn compare(bytes: &[u8]) -> u32 {
    let expected = witness(bytes);
    assert_eq!(plan_has_collection_code(bytes).unwrap(), expected, "input {bytes:?}");
    expected
}

fn main() {
    for (name, selected) in [("list_maxima", 0), ("collection", 1)] {
        let bytes = fs::read(format!("{name}.nm")).unwrap();
        assert_eq!(compare(&bytes), selected);
    }
    let mut vectors = Vec::new();
    let mut save = |bytes: &[u8]| {
        vectors.push(compare(bytes) as u8);
        vectors.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        vectors.extend_from_slice(bytes);
    };
    for token in [CODEC, SELECTED] {
        for end in 0..=token.len() {
            save(&token[..end]);
            save(&[CODEC, &token[..end]].concat());
            save(&[SELECTED, &token[..end]].concat());
        }
    }
    for i in 0..=255 {
        save(&[CODEC, SELECTED, &[i]].concat());
    }
    let mut seed = 0xb051_2e19_121f_8425u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let mut count = [0; 4];
    let mut bytes = Vec::new();
    for i in 0..1_000_000 {
        bytes.clear();
        for _ in 0..next() % 9 {
            match next() % 12 {
                0 | 1 => bytes.extend_from_slice(CODEC),
                2 | 3 => bytes.extend_from_slice(SELECTED),
                4 => bytes.extend_from_slice(&CODEC[..next() % CODEC.len()]),
                5 => bytes.extend_from_slice(&SELECTED[..next() % SELECTED.len()]),
                6 => bytes.extend_from_slice(b"0000000000 T _ZN10"),
                7 => bytes.extend_from_slice("λ\n🦀".as_bytes()),
                8 => bytes.extend_from_slice(b"exact_plan10collectioN\n"),
                9 => bytes.push(next() as u8),
                10 => bytes.push((next() % 32) as u8),
                _ => bytes.extend_from_slice(format!("{:08x}", next()).as_bytes()),
            }
        }
        count[compare(&bytes) as usize] += 1;
        if i % 4096 == 0 {
            save(&bytes);
        }
    }
    assert!(count.iter().all(|n| *n > 0));
    fs::write("symbols.bin", vectors).unwrap();
    println!("{count:?}");
}
