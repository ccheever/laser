fn main() {
    let s="Add IP address";
    let expected=panel_monitor::flipper::encoded(s);
    println!("pub fn test_encoded() -> bool:\n\tvar buf: FixedArray[u8, {}]=fixed_new()\n\tlet n=panel_encode(s: b\"{s}\", edit dst: buf.as_mut_slice())\n\treturn n=={} and base_compare(a: buf.as_slice(), b: b\"{expected}\")==0",expected.len(),expected.len());
}
