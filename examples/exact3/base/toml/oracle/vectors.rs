use std::fmt::Write;
include!(env!("POSITION"));

fn literal(s: &[u8]) -> String {
    let mut result = String::new();
    for b in s {
        write!(result, "\\x{b:02x}").unwrap();
    }
    result
}

fn main() {
    for (i, &(bytes, index)) in CASES.iter().enumerate() {
        let (line, col) = translate_position(bytes, index);
        println!("pub fn test_position_{i}() -> bool:\n\treturn base_toml_position(s: b\"{}\", index: {index})=={}", literal(bytes), ((line as u64)<<32) | (col as u64));
    }
}
