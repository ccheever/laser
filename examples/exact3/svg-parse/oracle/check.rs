use exact_svg_parse as r;
mod k { include!(concat!(env!("D"),"/abi/svg.rs")); }

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn hex() {
    let mut seed = 0x535647;
    for s in ["#ff0088", "#ddeeff", "#0000", "#00000000", "", "#abcd0", "#éé", " #abc"] {
        compare_hex(s);
    }
    for i in 0..4096 {
        let v = next(&mut seed);
        let s = format!("#{v:08X}");
        compare_hex(&s[..1 + i%9]);
        let [a,b,c,d]=v.to_be_bytes();
        assert_eq!(k::svg_pack_rgba(a,b,c,d).unwrap(), r::color::pack_rgba(a,b,c,d));
    }
    println!("4104 hex and 4096 pack cases");
}
fn compare_hex(s: &str) {
    assert_eq!(k::svg_parse_hex(s.as_bytes()).unwrap(), r::parse_hex(s).map_or(0, |v| (1<<32)|u64::from(v)), "{s}");
}
fn main() { hex(); }
