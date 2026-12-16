// The recorder calls only the reference crate. No K functions are linked.
extern crate alloc;
use exact_scene::*;
use exact_scene_images as images;
use std::io::Write;
use std::fs::File;

include!(concat!(env!("TMPDIR"), "/payload.rs"));

fn random(s:&mut u32)->u32 {
    *s=s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

fn word(w:&mut impl Write, n:u32) {w.write_all(&n.to_le_bytes()).unwrap()}
fn wide(w:&mut impl Write, n:u64) {w.write_all(&n.to_le_bytes()).unwrap()}
fn bytes(w:&mut impl Write, b:&[u8]) {
    word(w,b.len().try_into().unwrap());
    w.write_all(b).unwrap()
}

fn parse_reorder_drop_payload(raw:&str)->Option<ReorderDropPayload> {
    let v=exact_scene::parse_reorder_drop_payload(raw);
    let mut w=std::fs::OpenOptions::new().append(true).open("payload.bin").unwrap();
    bytes(&mut w,raw.as_bytes());
    word(&mut w,v.is_some() as u32);
    if let Some(p)=&v {
        word(&mut w,p.before_key.is_some() as u32);
        for s in [&p.item_key,p.before_key.as_deref().unwrap_or_default(),&p.from_list_id,&p.to_list_id] {
            bytes(&mut w,s.as_bytes());
        }
    }
    v
}

fn main() {
    exgl::harvest();
    layout::harvest();
    apply::harvest();
    wire::harvest();
    tier::harvest();
    let mut seed=0x5ced;
    File::create("payload.bin").unwrap();
    payload_fixtures();
    // Keep escaped code units intact until they reach the Rust and K parsers.
    for units in [r"\uD800\uDBFF", r"\uD800\uDC00", r"\uDBFF\uDFFE",
                  r"\uDBFF\uDFFF", r"\uDBFF\uE000"] {
        parse_reorder_drop_payload(&format!(r#"["{units}",null,"b","c"]"#));
    }
    for tail in ["\r", "\r\n\t \r\n", "\u{b}", "\u{c}", "\u{e}"] {
        parse_reorder_drop_payload(&format!("[\"a\",null,\"b\",\"c\"]{tail}"));
    }
    for before in ["null", r#""""#, r#""a""#] {
        parse_reorder_drop_payload(&format!(r#"["",{before},"é","🌍"]"#));
    }
    for len in 1023..=1025 {
        let base=r#"["",null,"a","b"]"#;
        parse_reorder_drop_payload(&format!(r#"["{}",null,"a","b"]"#,"a".repeat(len-base.len())));
    }
    let tokens=["",r"\uD800\uDC00",r"\uD800",r"\uDFFF",r"\u0041","A",r"\u0000",r"\u0FFF","🌍","é",r"\t\r\n\b\f\/",r"\x","new"];
    for _ in 0..64 {
        let mut pick=||tokens[random(&mut seed) as usize%tokens.len()];
        parse_reorder_drop_payload(&format!(" [\"{}\", \"{}\", \"{}\", \"{}\"] ",pick(),pick(),pick(),pick()));
    }
    let mut keys=File::create("keys.bin").unwrap();
    for i in [0,1,62,63,64,127,u32::MAX].into_iter().chain((0..32).map(|_|random(&mut seed))) {
        let n=Node{node:i,generation:!i,..Default::default()};
        word(&mut keys,i);
        wide(&mut keys,Header::table_bit(i));
        wide(&mut keys,n.key());
    }
    let mut roles=File::create("roles.bin").unwrap();
    for v in images::Role::SPELLINGS.split(' ').chain(["img","Presentation","nonsense tab link","doc-noteref"," ","nonsense","\u{a0}","\u{b}","A\tbutton"]) {
        bytes(&mut roles,v.as_bytes());
        word(&mut roles,Role::authored(v).map(|x|x.map_or(u32::MAX-1,|r|r as u32)).unwrap_or(u32::MAX));
        word(&mut roles,images::Role::authored(v).map(|x|x.map_or(u32::MAX-1,|r|r as u32)).unwrap_or(u32::MAX));
        bytes(&mut roles,Role::authored(v).err().unwrap_or_default().as_bytes());
        bytes(&mut roles,images::Role::authored(v).err().unwrap_or_default().as_bytes());
    }
    let mut styles=File::create("styles.bin").unwrap();
    for i in 0..64 {
        let tint=(i&4!=0).then(||[random(&mut seed),random(&mut seed)]);
        let palette:Vec<_>=(0..i%6).map(|_|[random(&mut seed),random(&mut seed),random(&mut seed)]).collect();
        let style=images::ImageStyle::for_image(i,i&1,i&2,tint,i&8,i&16,&palette);
        for v in [i,tint.unwrap_or_default()[0],tint.unwrap_or_default()[1]] {word(&mut styles,v)}
        for &v in palette.as_flattened() {word(&mut styles,v)}
        word(&mut styles,style.is_some() as u32);
        if let Some(s)=style {
            for v in [s.node,s.fit,s.extend,s.tint,s.light,s.dark,s.symbol_ink,s.symbol_rendering,s.palette_count,
                      s.palette_1_light,s.palette_1_dark,s.palette_1_role,s.palette_2_light,s.palette_2_dark,s.palette_2_role,
                      s.palette_3_light,s.palette_3_dark,s.palette_3_role] {word(&mut styles,v)}
        }
    }
    let mut frames=File::create("frames.bin").unwrap();
    let mut g=PixelGrid::default();
    for s in [1.0,1.5,2.,3.,f64::NAN,-1.] {
        g.update(&Snapshot::default(),true,s,&[],[]);
        for y in [-0.5,0.5,0.125,338.828125,0.25,random(&mut seed) as i32 as f64/65536.] {
            let rect=[0.,y,352.,50.];
            wide(&mut frames,s.to_bits());
            for v in rect.into_iter().chain(g.frame(None,rect)) {wide(&mut frames,v.to_bits())}
        }
    }
    let mut trace=File::create("trace.bin").unwrap();
    let (ops,values,expected)=producer::reference(192);
    for ((op,v),row) in ops.iter().zip(values).zip(expected.chunks_exact(6)) {
        word(&mut trace,*op);
        wide(&mut trace,v);
        for &x in row {wide(&mut trace,x)}
    }
}
mod producer;
mod exgl;
mod layout;
mod apply;
mod wire;
mod tier;
