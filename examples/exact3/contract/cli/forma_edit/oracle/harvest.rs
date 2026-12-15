include!("literal.rs");
fn main() {
    for s in INPUTS.iter().copied().chain(["", "\r", "\u{0}\u{f}\u{10}\u{1f} ", "~\u{7f}\u{80}\u{9f}\u{a0}", "é🌿"]) {
        let lit = string_literal(s);
        println!("{}\t{}", hex(s), hex(&lit));
    }
}
fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|x|format!("{x:02x}")).collect()
}
