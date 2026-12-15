use contract_lower::params;
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn names(id:&str, p:&str) {
    println!("names\t{}\t{}\t{}\t{}", hex(id),hex(p),hex(&params::token_name(id,p)),hex(&params::full_name(id,p)));
}
fn main() {
    for id in ["post.contract#PostButton","screens/post.contract#PostButton","App","","#","a#b#c","a#","é#🦀"] {
        names(id,"radius");
    }
    names("","");
    let mut seed=1245u32;
    for _ in 0..24 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        names(&format!("f{seed}.contract#C"),&format!("n{}",seed%11));
    }
}
