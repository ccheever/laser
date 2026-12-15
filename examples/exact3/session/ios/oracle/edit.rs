pub fn capture() {
    for (i,text) in ["","component App\n  view\n    text \"A\"\n","a\0b","\u{00e1}"].into_iter().enumerate(){
        let expected=exact_session_host::revision_of(&[],text.as_bytes());
        let quoted=text.as_bytes().iter().map(|byte|format!("\\x{byte:02x}")).collect::<String>();
        println!("pub fn test_ios_digest_{i}() -> bool:\n\tfacets fuel\n\tvar actual: FixedArray[u8,16]=fixed_new()");
        println!("\tif ios_preimage(text: b\"{quoted}\", expected: b\"wrong\", edit actual: actual.as_mut_slice())!=1: return false");
        println!("\treturn ios_preimage(text: b\"{quoted}\", expected: b{expected:?}, edit actual: actual.as_mut_slice())==0");
    }
}
