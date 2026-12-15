use std::hint::black_box;
use std::time::Instant;
include!(env!("ABI"));

fn emit(scoped: bool, journal: bool) -> String {
    let mut bytes = vec![0; 512];
    let n = web_derive_emit(scoped as u8, journal as u8, &mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}

fn reference(a: bool, b: bool) -> String {
    derive::runtime(a, b).unwrap()
}

fn hex(text: &str) -> String {
    text.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    if std::env::args().any(|arg| arg == "generated") { return generated(); }
    let bench = std::env::args().any(|arg| arg == "bench");
    if bench && std::env::var_os("DERIVES_MEMORY").is_some() {
        measure();
        return;
    }
    for a in [false, true] {
        for b in [false, true] {
            let rust = reference(a, b);
            assert_eq!(rust, emit(a, b));
            if !bench {
                println!("runtime\t{}\t{}\t{}", a as u8, b as u8, hex(&rust));
            }
        }
    }
    if !bench {
        leaf_cases();
        field_cases();
        graph::cases();
        validators::cases();
    }
    if bench {
        measure();
    }
}
