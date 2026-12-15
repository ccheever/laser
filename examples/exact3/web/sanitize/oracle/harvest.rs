use exact_static_web::sanitize::escape_inline_script;

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let inputs: &[&str] = include!(env!("SCRIPT_INPUTS"));
    for s in inputs {
        println!("script\t{}\t{}", hex(s), hex(&escape_inline_script(s)));
    }
}
