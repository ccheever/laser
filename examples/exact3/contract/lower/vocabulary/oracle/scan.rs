// build.rs has no crate exports. Use the unedited Tok, lex and scan definitions.
include!(env!("VOCAB_SCANNER"));
mod k {
    include!(env!("VOCAB_ABI"));
}
fn main() {
    let mut count = 0u64;
    let mut errors = 0u64;
    let mut seed = 1086u32;
    let mut dst = [0; 8192];
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let extra = match seed % 6 {
            0 => "// => }\n",
            1 => "/* \n match x { */",
            2 => "\n\t",
            3 => " ",
            4 => "\x0b",
            _ => "",
        };
        let body = match i % 5 {
            0 => "some((3,4),[1,2]),",
            1 => "{ inner('}',\"no\") }",
            2 => "{},",
            3 => "a || b,",
            _ => "\"value\",",
        };
        let pattern = match i % 401 {
            0 => "other".into(),
            1 => "\"a\" if cond".into(),
            2 => "\"b\\n\"".into(),
            3 => "\"abc\"|".into(),
            4 => "_".into(),
            5 => "\"\"".into(),
            _ => format!("\"x{seed}\" | \"☀\n{}\"", seed % 999),
        };
        let src = format!("fn tag(x:&str){{ {extra}match x{{{pattern}=>{body} _=>None }} }}");
        let expected = std::panic::catch_unwind(|| scan(&lex(&src), "tag"));
        let answer = k::cl_vocab_build_scan(src.as_bytes(), b"tag", &mut dst).unwrap();
        let equal = match &expected {
            Ok(names) => {
                let out: Vec<_> = names.iter().flat_map(|s| s.bytes().chain([0])).collect();
                answer == out.len() as u64 && dst[..out.len()] == out
            }
            Err(payload) => {
                errors += 1;
                let reason = payload.downcast_ref::<String>().unwrap();
                answer & 0xffffffff == 1 && reason.contains(&format!("tags.rs:{}:", answer >> 32))
            }
        };
        if !equal {
            eprintln!("first scanner difference at {i} {src:?}, Rust {expected:?}, K {answer:x}");
            std::process::exit(1);
        }
        count += 1;
    }
    std::panic::set_hook(hook);
    println!("scanner {count}\nscanner_refusals {errors}");
}
