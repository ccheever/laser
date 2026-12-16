include!("scheme_body.rs");
fn lit(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|x| format!("\\x{x:02x}")).collect::<String>()
    )
}
fn main() {
    let tests = include_str!("launch_link_tests.rs");
    let mut ids = vec![
        "",
        ".",
        "org.exact.skeleton.",
        "org.exact3.",
        "org.exact.",
        "org.exact",
        "org.exact3",
        "org.exact.skeleton",
        "é",
        "0",
        "!!!A-.-9..",
        "@/AZaz09[{`:",
        "org.exact3.a_B",
    ];
    ids.extend(tests.split('"').filter(|x| x.starts_with("org.exact.")));
    let mut seed = 12345u32;
    let mut generated = Vec::new();
    for n in 0..32 {
        let mut s = String::new();
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(char::from((seed >> 24) as u8));
        }
        generated.push(s)
    }
    ids.extend(generated.iter().map(String::as_str));
    for (i, id) in ids.iter().enumerate() {
        println!("pub fn test_scheme_{i}() -> bool:\n\tfacets fuel\n\treturn check_scheme(id: {}, expected: {})",lit(id),lit(&app_url_scheme(id)));
    }
}
