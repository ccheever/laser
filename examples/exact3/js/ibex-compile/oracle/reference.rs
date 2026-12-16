use exact_js_api::RuntimeFault;
use exact_js_ibex_compile::compile_module;

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let original = include_str!(env!("JIC_SOURCE"));
    let bypass = original
        .split_once("let src = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    for s in [
        bypass,
        "navigator",
        "self",
        "document",
        "'oops",
        "/*",
        "\\u0",
        "1e+",
        "eval(); self; document",
    ] {
        match compile_module("bypass.ts", s) {
            Err(RuntimeFault::ForbiddenGlobal { name }) => {
                println!("check\t{}\t3\t{}", hex(s.as_bytes()), hex(name.as_bytes()));
            }
            result => panic!("{s:?}: {result:?}"),
        }
    }
}
