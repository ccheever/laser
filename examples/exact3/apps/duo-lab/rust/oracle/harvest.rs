include!(concat!(env!("CARGO_MANIFEST_DIR"),"/src/lib.rs"));
fn main() {
    let Value::Record(w) = DuoData.query("keyboardRows",&[]).unwrap() else {panic!()};
    let bytes=w[1].to_bytes();
    let s=bytes.iter().map(|b|format!("\\x{b:02x}")).collect::<String>();
    println!("pub fn test_keyboard() -> bool:\n\tvar buf: FixedArray[u8, {}]=fixed_new()\n\tlet n=duo_keyboard(rows: 40, edit dst: buf.as_mut_slice())\n\treturn n=={} and base_compare(a: buf.as_slice(), b: b\"{}\")==0",bytes.len(),bytes.len(),s);
}
