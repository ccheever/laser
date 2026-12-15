// Extract the case data of this Rust toolchain. Only data crosses into K.
// Each change is a 24-bit scalar and a zero-padded triple. Context rows
// begin a run of unchanged Final_Sigma properties.
fn put(bytes: &mut Vec<u8>, c: char) {
    bytes.extend(&(c as u32).to_le_bytes()[..3]);
}
fn table(name: &str, data: &[u8]) {
    print!("const BASE_{name}: Slice[u8]=b\"");
    for byte in data {
        print!("\\x{byte:02x}");
    }
    println!("\"");
}
fn main() {
    assert_eq!(char::UNICODE_VERSION,(18,0,0));
    let mut flags = vec![0u8; 0x110000];
    let mut pairs = Vec::new();
    let mut contexts = Vec::new();
    let mut prev = 9;
    for c in char::MIN..=char::MAX {
        let last = |a: &str| format!("{a}{c}Σ").to_lowercase().ends_with('ς');
        let kind = if last("") {
            1
        } else if last("A") {
            2
        } else {
            0
        };
        if kind != prev {
            put(&mut contexts, c);
            contexts.push(kind);
            prev = kind;
        }
        let lo: Vec<_> = c.to_lowercase().collect();
        let hi: Vec<_> = c.to_uppercase().collect();
        let changed = lo != [c] || hi != [c];
        flags[c as usize] = c.is_alphabetic() as u8
            | ((c.is_numeric() as u8) << 1)
            | ((c.is_whitespace() as u8) << 2)
            | ((c.is_control() as u8) << 3)
            | ((c.is_uppercase() as u8) << 4)
            | ((c.is_lowercase() as u8) << 5)
            | ((changed as u8) << 6) | (((kind != 0) as u8) << 7);
        if changed {
            put(&mut pairs, c);
            for mut mapping in [lo, hi] {
                assert!(mapping.len() <= 3);
                mapping.resize(3, '\0');
                for x in mapping {
                    put(&mut pairs, x);
                }
            }
        }
    }
    table("PAIRS", &pairs);
    table("CONTEXT", &contexts);
    let mut pages = Vec::new();
    let mut data = Vec::new();
    for block in flags.chunks_exact(256) {
        let index = data.chunks_exact(256).position(|v| v==block)
            .unwrap_or_else(|| { data.extend(block); data.len()/256 - 1 });
        pages.push(u8::try_from(index).unwrap());
    }
    table("PAGES", &pages);
    table("FLAGS", &data);
}
