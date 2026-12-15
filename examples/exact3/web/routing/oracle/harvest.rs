include!("reference.rs");

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn vector(op: &str, flags: u32, s: &str, name: &str, output: &str) {
    println!("{op}\t{flags}\t{}\t{}\t{}", hex(s), hex(name), hex(output));
}
fn main() {
    let select = |s: &str, name: &str| {
        for yes in [false, true] {
            vector("select", yes as u32, s, name, &select_template(s, name, yes));
        }
    };
    for name in ["mixed-kept","owner-kept"] {
        select(include_str!("route-instances.js"),name);
    }
    for name in ["fallback","tabs"] {
        let s=include_str!("route-session.js");
        select(s,name);
        select(&select_template(s,"fallback",true),name);
    }
    select("","");
    select("λ/*x{*/東京/*}else{*/🦊/*}x*/","x");
    select("/*{*//*}else{*//*}*/","");
    let mut seed = 0x1020abcu32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = format!("x{seed}");
        select(&format!("/*{key}{{*/a/*}}else{{*/b/*}}{key}*/z").repeat(1+(seed%4) as usize), &key);
    }
}
