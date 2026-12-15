fn sniff(s: &[u8]) -> bool {
    let v=exact_svg_file::sniff(s);
    println!("VECTOR {v}:{}",s.iter().map(|b|format!("{b:02x}")).collect::<String>());
    v
}

#[test]
fn bounds() {
    for s in ["","<svg","<svg>","<svg\u{2005}","<!--","<?","<!doctype","<!-- --> <svg/>","<svg:svgx","<?x?><!doctype><svg/>"] {
        sniff(s.as_bytes());
    }
    for i in 4091..4094 {
        sniff(format!("{}<svg>"," ".repeat(i)).as_bytes());
    }
    sniff(format!("{}é<svg>"," ".repeat(4095)).as_bytes());
    let mut x=77u32;
    for _ in 0..32 {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        sniff(&[60,115,118,103,(x>>24) as u8]);
    }
}
