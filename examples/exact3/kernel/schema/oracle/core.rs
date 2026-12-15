use super::{k,r,random};
use r::paint_order::*;
pub fn check(seed:&mut u32) {
    for kind in ["","date","time","datetime-local","button","file","select","checkbox","radio","progress","range","other","é"] {
        for role in ["switch","","button"] {
            for value in [false,true] {
                for ty in r::NodeType::ALL {
                    let want=r::ControlKind::from_parts(ty,Some(kind),Some(role),value).map_or(u32::MAX,|v|v as u32);
                    assert_eq!(k::sc_control(ty as _,kind.as_bytes(),role.as_bytes(),value).unwrap(),want);
                }
            }
        }
    }
    let words=["","none","auto","container","keyboard","top","right","bottom","left","align","other","bottom align bottom"];
    for a in words {for b in words {for c in words {
        let text=format!("{a} {b} {c}");
        for s in [text.trim(),&text] {for plan in [false,true] {
            use r::safe_area::Ignore;
            let want=if plan {Ignore::from_plan(s)} else {Ignore::parse(s)};
            assert_eq!(k::sc_ignore(s.as_bytes(),plan).unwrap(),want.map_or(u32::MAX,|v|v.bits() as u32),"{s}");
        }}
    }}}
    for style in ["glass","plain","glass-clear","gray","bordered","xglass",""] {for d in [false,true] {
        assert_eq!(k::sc_button_policy(style.as_bytes(),d).unwrap(),button_policy(style,d));
    }}
    for i in 0..4096 {
        let mut x=||f32::from_bits(random(seed));
        let (w,h,a,b)=if i==0 {(0.,0.,1.,1.)} else {(x(),x(),x(),x())};
        let corner=i%2==0;
        let mut p=[0.;4];
        assert!(k::sc_line(w,h,a,b,corner,&mut p).unwrap());
        let [(x,y),(z,t)]=r::gradient::line([w,h],[a,b],corner);
        for (v,e) in p.into_iter().zip([x,y,z,t]) {assert!(v.to_bits()==e.to_bits() || v.is_nan() && e.is_nan());}
    }
    for n in 0..64 {
        let mut flags=vec![]; let mut zs=vec![]; let mut rows=vec![];
        for j in 0..n {
            let f=random(seed)>>25;
            let z=match j%5 {0=>None,1=>Some(0),2=>Some(i32::MIN),3=>Some(i32::MAX),_=>Some(random(seed) as i32)};
            let own=Own{positioned:f&1!=0,stacks:f&2!=0,policy:f&4!=0,outside:f&8!=0,z};
            let child=Child{own,isolated:f&16!=0,potentials:Potentials{z:f&32!=0,level0:f&64!=0}};
            let v=z.unwrap_or(0);
            assert_eq!(k::sc_rank(f,v).unwrap(),rank(&own,child.isolated));
            let p=contribution(&child);
            assert_eq!(k::sc_contribution(f,v).unwrap(),p.z as u32+2*p.level0 as u32);
            flags.push(f); zs.push(v); rows.push(child);
        }
        let p=potentials(&rows);
        assert_eq!(k::sc_potentials(&flags,&zs).unwrap(),p.z as u32+2*p.level0 as u32);
        let mut bytes=vec![99;n];
        assert!(k::sc_decide(&flags,&mut bytes).unwrap());
        assert_eq!(bytes,decide(&rows.iter().map(|c|(c.own,c.potentials)).collect::<Vec<_>>()).into_iter().map(u8::from).collect::<Vec<_>>());
    }
    println!("controls 2964, ignore 6912, policy 14, gradient 4096, paint 64 sequences / 2016 children");
}
