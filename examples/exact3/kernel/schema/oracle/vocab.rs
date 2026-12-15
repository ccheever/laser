use super::{k,r};
pub fn check() {
    assert_eq!(k::sc_version().unwrap(),r::SCHEMA_VERSION);
    assert_eq!(k::sc_digest().unwrap(),r::SCHEMA_DIGEST);
    let mut dst=[0;256];
    let mut count=0;
    macro_rules! family { ($t:ident) => {{
        let f=stringify!($t).as_bytes();
        assert_eq!(k::sc_count(f).unwrap() as usize,r::$t::ALL.len());
        for (i,v) in r::$t::ALL.into_iter().enumerate(){
            let id=v as u32;
            assert_eq!(k::sc_id(f,i as _).unwrap(),id);
            assert_eq!(k::sc_wire(f,id).unwrap(),id);
            assert_eq!(k::sc_find(f,v.name().as_bytes()).unwrap(),id);
            let n=k::sc_name(f,id,&mut dst).unwrap();
            assert_eq!(&dst[..n as usize],v.name().as_bytes());
            let n=k::sc_pascal(v.name().as_bytes(),&mut dst).unwrap();
            assert_eq!(&dst[..n as usize],format!("{v:?}").as_bytes());
            count+=1;
        }
        assert_eq!(k::sc_find(f,b"?").unwrap(),u32::MAX);
        assert_eq!(k::sc_wire(f,65535).unwrap(),u32::MAX);
    }}}
    family!(NodeType);family!(StyleId);family!(PropId);family!(OpCode);
    macro_rules! enums { ($($t:ident),*)=>{$(family!($t);assert_eq!(k::sc_default(stringify!($t).as_bytes()).unwrap(),r::$t::default() as u32);)*} }
    include!(concat!(env!("S"),"/families.rs"));
    for p in r::PropId::ALL {
        assert_eq!(k::sc_prop(p as _).unwrap(),p.kind() as u32|((p.affects_measure() as u32)<<2)|((p.styleable() as u32)<<3));
        let (names,why)=p.image_hint().unwrap_or((&[],""));
        for (i,s) in names.iter().enumerate(){let n=k::sc_hint(p as _,i as _,&mut dst).unwrap();assert_eq!(&dst[..n as usize],s.as_bytes());}
        let n=k::sc_hint(p as _,u32::MAX,&mut dst).unwrap();
        if why.is_empty(){assert_eq!(n,u32::MAX);}else{assert_eq!(&dst[..n as usize],why.as_bytes());}
    }
    for s in r::StyleId::ALL {
        let id=s as u32;
        let mut code=s.codec() as u32;
        for (j,b) in [s.admits_auto(),s.refuses_percent(),s.affects_layout(),s.affects_text(),s.inherited()].into_iter().enumerate(){code|=(b as u32)<<(8+j);}
        assert_eq!(k::sc_style(id).unwrap(),code,"{s:?}");
        for (mode,names) in [s.capability().as_slice(),s.enum_names(),s.refused_enum_names()].into_iter().enumerate(){
            for (i,name) in names.iter().enumerate(){
                let n=k::sc_style_name(id,mode as _,i as _,&mut dst).unwrap();
                assert_eq!(&dst[..n as usize],name.as_bytes());
                if mode==1 {assert_eq!(k::sc_enum_from_name(id,name.as_bytes()).unwrap(),s.enum_from_name(name).map_or(u32::MAX,u32::from));}
            }
            if mode>0||names.is_empty(){assert_eq!(k::sc_style_name(id,mode as _,names.len() as _,&mut dst).unwrap(),u32::MAX);}
        }
    }
    use r::StyleMask as M;
    let masks=[M::EMPTY,M::ALL,M::LAYOUT,M::TEXT,M::INHERITED,M::RESERVED,M::rare(),M::cold(),M::ordinary(),M::of(r::StyleId::Height)];
    for (i,m) in masks.into_iter().enumerate(){
        let mut a=[0;4];
        assert!(k::sc_mask(i as _,1,&mut a).unwrap()); assert_eq!(a,m.words);
        for b in masks {for (op,expected) in [m.intersect(b),m.union(b),m.minus(b)].into_iter().enumerate(){
            let mut d=[0;4];
            assert_eq!(k::sc_algebra(&a,&b.words,op as _,&mut d).unwrap(),expected.count());
            assert_eq!(d,expected.words);
            let mut at=0;
            for id in expected.iter(){assert_eq!(k::sc_next(&d,at).unwrap(),id.bit());at=id.bit()+1;}
            assert_eq!(k::sc_next(&d,at).unwrap(),u32::MAX);
        }}
    }
    println!("vocabulary {count} rows in 91 families, 326 props, 256 styles, 300 mask pairs/ops");
}
