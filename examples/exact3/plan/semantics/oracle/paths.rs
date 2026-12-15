use exact_plan::is_portable_asset_path;
fn main() {
    let mut inputs = vec![include!("fixtures.rs")].concat();
    inputs.extend([
        ".", "..", "...", "x/", "x/.", ".x", "x/..", "a\0", "a\x7f", "字/é", "a\x1eb","a\x1fb","a b","a!b","a~b","a\x7fb",
    ]);
    let mut seed = 23u32;
    let mut random = Vec::new();
    for _ in 0..60 {
        let mut s = String::new();
        for _ in 0..seed % 12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(((seed >> 24) & 127) as u8 as char);
        }
        seed = seed.wrapping_add(1);
        random.push(s);
    }
    inputs.extend(random.iter().map(String::as_str));
    for (i, s) in inputs.iter().enumerate() {
        let bytes = s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>();
        println!("pub fn test_plan_path_{i}() -> bool:\n\treturn plan_is_portable_asset_path(b\"{bytes}\")=={}",is_portable_asset_path(s));
    }
}
