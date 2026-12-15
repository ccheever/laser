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
fn main() { ids(); hex(); }

fn ids(){
    for v in 0..=255u8 {
        let node=r::NodeType::from_wire(v);
        let id=u32::from(v);
        assert_eq!(k::svg_node(id).unwrap(),node.map_or(u32::MAX,|x|x as u32));
        assert_eq!(k::svg_element(id).unwrap(),node.is_some_and(|x| x.is_svg_element()));
        let mut bytes=[0;20];
        let n=k::svg_tag(id,&mut bytes).unwrap() as usize;
        assert_eq!(&bytes[..n],node.and_then(|x|x.svg_tag()).unwrap_or("").as_bytes());
    }
    for id in 0..=65535u32 {
        assert_eq!(k::svg_prop(id).unwrap(),r::PropId::from_wire(id as u16).map_or(u32::MAX,|x|x as u32));
        assert_eq!(k::svg_style(id).unwrap(),r::StyleId::from_bit(id).map_or(u32::MAX,|x|x as u32));
    }
    assert_eq!(k::svg_style(u32::MAX).unwrap(),u32::MAX);
    for role in r::COLOR_ROLES { assert!(k::svg_role(role.as_bytes()).unwrap()); }
    println!("256 nodes, 65536 props, 65537 style bits and 44 roles");
}
