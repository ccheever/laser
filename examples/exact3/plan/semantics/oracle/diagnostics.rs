use exact_plan::*;
include!("labels.rs");
include!("errors.rs");
fn literal(text: &str) -> String {
    format!(
        "b\"{}\"",
        text.bytes()
            .map(|v| format!("\\x{v:02x}"))
            .collect::<String>()
    )
}
fn main() {
    for (i, e) in error_cases().iter().enumerate() {
        let (words, [a, b, c]) = project_error(e);
        let expected = e.to_string();
        let size = expected.len();
        println!("pub fn test_plan_diagnostic_{i}() -> bool:\n\tvar w: FixedArray[u64,8]=fixed_new()\n\tvar dst: FixedArray[u8,{size}]=fixed_new()");
        for (i, v) in words.into_iter().enumerate() {
            println!("\tw[{i}]={v}");
        }
        let input = format!(
            "words: w.as_slice(), a: {}, b: {}, c: {}",
            literal(a),
            literal(b),
            literal(c)
        );
        println!("\tdst[0]=255\n\tlet need=plan_semantics_display({input}, edit output: dst.as_mut_slice().take_mut({}))",size-1);
        println!("\tif need!={size} or dst[0]!=255: return false");
        println!("\tlet n=plan_semantics_display({input}, edit output: dst.as_mut_slice())");
        println!(
            "\treturn n=={size} and base_compare(a: dst.as_slice(), b: {})==0",
            literal(&expected)
        );
    }
}
