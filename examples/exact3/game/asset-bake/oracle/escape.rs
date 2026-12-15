// Regenerate the pinned toolchain's str Debug escaping table. The K
// library embeds this data and does not invoke Rust during a build.
fn main(){
    let mut ranges=Vec::new();
    let mut inside=false;
    for u in 1..=0x110000u32 {
        let escaped=char::from_u32(u).is_some_and(|c|format!("{:?}",c.to_string()).starts_with("\"\\u{"));
        if escaped!=inside{
            ranges.push(u);
            inside=escaped;
        }
    }
    println!("// Unicode escape boundaries from oracle/escape.rs, {} ranges.",ranges.len()/2);
    print!("const AB_ESCAPES: Slice[u8]=b\"");
    for value in ranges {for b in value.to_le_bytes(){print!("\\x{b:02x}");}}
    println!("\"");
}
