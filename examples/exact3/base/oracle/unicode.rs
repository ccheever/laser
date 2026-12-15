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
        if lo != [c] || hi != [c] {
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
}
