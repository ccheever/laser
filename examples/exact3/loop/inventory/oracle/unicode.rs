// Rust string Debug escapes non-printing scalars including combining marks.
fn main() {
    let mut ranges=Vec::<u32>::new();
    for x in 128..=0x110000 {
        let hidden=char::from_u32(x).is_some_and(|c| c.escape_debug().next()==Some('\\'));
        if hidden!=(ranges.len()%2==1) { ranges.push(x); }
    }
    print!("const LO_INVENTORY_HIDDEN: Slice[u8]=b\"");
    for x in ranges {
        for byte in x.to_le_bytes() {print!("\\x{byte:02x}");}
    }
    println!("\"");
}
