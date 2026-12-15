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
fn main() { colours(); ids(); hex(); }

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

fn colour(s:&str){
    use r::{SvgPaint as P,ParsedColor as C};
    let text=s.as_bytes();
    let check=|p:k::SvgPaint, v:Option<P>|{
        let expected=match v {
            None=>(0,0,0),
            Some(P::Color(C::Fixed(a)))=>(1,a,0),
            Some(P::Color(C::LightDark(a,b)))=>(2,a,b),
            Some(P::Color(C::Unsupported(why)))=>(match why{"role"=>3,"platform"=>4,"profiled"=>5,"wide-gamut"=>6,_=>panic!()},0,0),
            Some(P::None)=>(7,0,0),Some(P::CurrentColor)=>(8,0,0),
            Some(P::Url(id))=>{assert_eq!(&s[p.a as usize..p.b as usize],id);(9,p.a,p.b)}
        };
        assert_eq!((p.kind,p.a,p.b),expected,"{s}");
    };
    check(k::svg_parse_paint(text).unwrap(),P::parse(s));
    check(k::svg_parse_color_value(text).unwrap(),r::parse_color_value(s).map(P::Color));
    assert_eq!(k::svg_parse_srgb(text).unwrap(),r::parse_srgb(s).map_or(0,|v|1<<32|u64::from(v)),"{s}");
    assert_eq!(k::svg_top_level_comma(text).unwrap(),r::top_level_comma(s).map_or(u32::MAX,|v|v as u32));
}
fn colours(){
    let mut cases=vec!["none","currentColor","#ff0088","light-dark(#112233, #ddeeff)","url(#grad)","-exact-platform-color(labelColor)","oklch(0.7 0.2 140)","url(#a) url(#b)","url(#a) none","url(#a) #ff0000","URL( '#🦀' ) red","url(#)","url(#a) foo","url(#a","transparent","  \u{3000}ReD\u{85}","color(--xyz)","COLOR(--a)","color( --a 1 2 3)","light-dark(rgb(20,3,5),hsl(140 0% 40%))","light-dark(red,currentcolor)","light-dark(bad,blue)","rgb(1 2 3 / none)","rgb(1,2,3,0.2)","hsl(3turn 10 1)","hwb(-34 0% 100%)","color(display-p3 1 2 .3)","rgba(0 0 0 / 3e400)","hsl(1e222 5% 23%)","x),a","rgb(1,2%,3)","rgb(1. 0 0)","rgb(0 0 0/50%)","hsl(1rad,20%,30%)","", "lab(none 1 2)"];
    cases.extend(r::COLOR_ROLES);
    cases.extend(include_str!("names.txt").lines());
    let mut seed=910;
    for s in &cases {colour(s);}
    for _ in 0..2048 {
        let [a,b,c,d]=next(&mut seed).to_be_bytes();
        let name=["hsl","hwb","rgb","rgba","lch","oklab","oklch","x"][a as usize%8];
        colour(&format!("{name}({b} {c}% {d}% / .{a})"));
    }
    std::thread::Builder::new().stack_size(512*1024).spawn(||colour(&"url(#a)".repeat(50000))).unwrap().join().unwrap();
    println!("{} paint, colour, srgb and comma cases",cases.len()+2049);
}
