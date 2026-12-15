// Snapshot the pinned toolchain's Unicode property for str Debug.
// Each little-endian boundary toggles between printable and escaped.
// Quoting, short escapes, UTF-8 decoding and formatting live in K.
fn main() {
    let mut escaped = false;
    let mut table = String::new();
    for code in 0..=0x10ffff {
        let Some(ch) = char::from_u32(code) else {
            continue;
        };
        let next = format!("{:?}", ch.to_string()).starts_with("\"\\u{");
        if next != escaped {
            for b in code.to_le_bytes() {
                table.push_str(&format!("\\x{b:02x}"));
            }
            escaped = next;
        }
    }
    println!("// Frozen Unicode boundaries from oracle/debug_table.rs, rustc 1.100.1.");
    println!("fn plan_strings_escape(code: u32) -> bool:");
    println!("\tfacets no_gc, fuel");
    println!("\tlet boundaries=b\"{table}\"");
    println!("\tvar lo: u32=0");
    println!("\tvar hi=boundaries.len/4");
    println!("\twhile lo<hi:");
    println!("\t\tlet mid=lo+(hi-lo)/2");
    println!("\t\tif boundaries.read_u32_le(mid*4)<=code: lo=mid+1");
    println!("\t\telse: hi=mid");
    println!("\treturn (lo&1)==1");
}
