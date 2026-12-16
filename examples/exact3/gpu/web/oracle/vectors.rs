include!("browser.in");
fn bytes(b: &[u8]) -> String {
    b.iter().map(|v| format!("\\x{v:02x}")).collect()
}
fn main() {
    requests();
    submissions();
    let replies = reply_examples();
    let b = encode_replies(&replies);
    assert_eq!(decode_replies(&b).unwrap(), replies);
    println!("const reply_bytes: Slice[u8]=b\"{}\"", bytes(&b));
    println!(
        "pub fn test_roundtrip() -> bool:\n\tvar w: FixedArray[u32,8192]=fixed_new()\n\tvar d: FixedArray[u8,{}]=fixed_new()\n\tif wb_replies(edit w: w.as_mut_slice(), src: reply_bytes)!=0: return false\n\treturn wb_poll(edit w: w.as_mut_slice(), edit dst: d.as_mut_slice())==0 and w[2]==reply_bytes.len and d.as_slice().eq_at(0, reply_bytes)",
        b.len()
    );
    for i in 0..b.len() {
        assert!(decode_replies(&b[..i]).is_err());
        let mut bad = b.clone();
        bad[i] ^= 1;
        assert!(decode_replies(&bad).is_err());
    }
    for a in (0..b.len()).step_by(32) {
        let z = (a + 32).min(b.len());
        println!(
            "pub fn test_damage_{a}() -> bool:\n\tvar w: FixedArray[u32,8192]=fixed_new()\n\tvar d: FixedArray[u8,{}]=fixed_new()\n\tfor j in 0..<reply_bytes.len:\n\t\td[j]=reply_bytes[j]\n\tfor i in {a}..<{z}:\n\t\tif wb_replies(edit w: w.as_mut_slice(), src: reply_bytes.take(i))==0: return false\n\t\td[i]=as_u8(as_u32(d[i])^1)\n\t\tif wb_replies(edit w: w.as_mut_slice(), src: d.as_slice())==0: return false\n\t\td[i]=reply_bytes[i]\n\treturn true",
            b.len()
        );
    }
}
