use super::{r,k};
fn field(key:&[u8],i:usize,j:usize,s:&str){
    let mut text=[0;2048];
    let n=k::sc_table(key,i as _,j as _,&mut text).unwrap();
    assert_eq!(n as usize,s.len(),"{key:?} {i} {j} {s}");
    assert_eq!(&text[..n as usize],s.as_bytes());
}
pub fn check(){
    let mut buf=[0;4096];
    let mut ends=[0;1024];
    for node in r::NodeType::ALL{
        let n=k::sc_svg_tag(node as _,&mut buf).unwrap();
        assert_eq!((n!=u32::MAX).then(||&buf[..n as usize]),node.svg_tag().map(str::as_bytes));
        let mut d=[0.;2];
        let flag=k::sc_object_size(node as _,&mut d).unwrap();
        assert_eq!((flag!=u32::MAX).then_some(((d[0],d[1]),flag==1)),node.default_object_size());
    }
    for prop in r::PropId::ALL{
        let spec=k::sc_length_spec(prop as _).unwrap();
        let Some((list,words))=prop.svg_attribute_length_spec() else {assert_eq!(spec,u32::MAX);continue};
        assert_eq!(list,spec&1!=0);
        for (j,word) in words.iter().enumerate(){
            let n=k::sc_length_keyword(prop as _,j as _,&mut buf).unwrap();
            assert_eq!(&buf[..n as usize],word.as_bytes());
        }
    }
    for style in r::StyleId::ALL{
        let mask=r::StyleMask::of(style);
        for column in [false,true]{
            assert_eq!(k::sc_row_box(&mask.words,column,false).unwrap(),r::bars::authored_row_box(mask,column));
        }
        assert_eq!(k::sc_row_box(&mask.words,false,true).unwrap(),r::bars::authored_subtitle_box(mask));
    }
    for code in 0..=u16::MAX{
        let mut result=[0;3];
        assert!(k::sc_unpack(code as _,&mut result).unwrap());
        assert_eq!((result[0],result[1],result[2]),r::ScrollEdgeEffect::unpack_style(code));
    }
    println!("bars 768 authored masks, 38 SVG and object size cases, 326 attribute descriptors, 65536 unpackings");
    for (key,len) in [("ariaRoles",r::ARIA_ROLES.len()),("roles",r::ROLE_KEYS.len()),("colors",r::COLOR_ROLES.len()),("symbols",r::SYMBOL_ROLES.len()),("controls",r::CONTROLS.len()),("materials",r::MATERIALS.len()),("buttonStyles",r::BUTTON_STYLES.len()),("metrics",r::METRICS.len()),("scale",r::SCALE.len()),("lengths",r::NAMED_LENGTHS.len()),("textStyles",r::TEXT_STYLES.len()),("lengthRamps",r::LENGTH_RAMPS.len())]{
        assert_eq!(k::sc_table_count(key.as_bytes()).unwrap() as usize,len);
    }
    for (key,values) in [("ariaRoles",r::ARIA_ROLES),("lengths",r::NAMED_LENGTHS),("materials",r::MATERIALS),("buttonStyles",r::BUTTON_STYLES),("symbols",r::SYMBOL_ROLES)] {
        for (i,&name) in values.iter().enumerate(){
            field(key.as_bytes(),i,if key=="lengths"||key=="ariaRoles"{usize::MAX}else{0},name);
            assert_eq!(k::sc_table_find(key.as_bytes(),name.as_bytes()).unwrap(),i as u32);
        }
    }
    for (i,&name) in r::BUTTON_STYLES.iter().enumerate(){
        let b=r::button_style(name).unwrap();
        for (j,s) in [b.ios,b.ios_before_26,b.macos,b.look].into_iter().enumerate(){field(b"buttonStyles",i,j+1,s);}
    }
    for (i,&name) in r::MATERIALS.iter().enumerate(){
        let m=r::material(name).unwrap();
        field(b"materials",i,1,m.ios);field(b"materials",i,2,m.macos);
        for (j,v) in [m.blur,m.saturate].into_iter().enumerate(){assert_eq!(k::sc_table_number(j as _,i as _,0).unwrap(),v);}
        for (j,tint) in [m.light,m.dark].into_iter().enumerate(){assert_eq!(k::sc_rgba(true,i as _,j as _).unwrap(),u32::from_be_bytes(tint) as u64);}
    }
    for (i,c) in r::COLOR_ROLES.iter().enumerate(){
        for (j,s) in [c.name,c.alias,c.ios,c.macos].into_iter().enumerate(){field(b"colors",i,j,s);}
        for (j,rgba) in [c.light,c.dark,c.neutral_light,c.neutral_dark].into_iter().enumerate(){assert_eq!(k::sc_rgba(false,i as _,j as _).unwrap(),rgba as u64);}
    }
    for (i,&name) in r::SYMBOL_ROLES.iter().enumerate(){
        let (sf,path,_)=r::symbol(name).unwrap();
        field(b"symbols",i,1,sf);field(b"symbols",i,2,path);
        for input in [name,&format!("sf/{sf}"),sf,&sf.replace('.',"_")]{
            for set in [r::SymbolSet::Web,r::SymbolSet::Fluent,r::SymbolSet::Material]{
                let v=r::symbol_path_in(input,set);
                let flags=v.map_or(0,|p|1+2*p.filled as u32+4*p.even_odd as u32);
                assert_eq!(k::sc_symbol(input.as_bytes(),set as _,3,&mut buf).unwrap(),flags,"{input}");
                let n=k::sc_symbol(input.as_bytes(),set as _,1,&mut buf).unwrap();
                assert_eq!((n!=u32::MAX).then(||&buf[..n as usize]),v.map(|p|p.d.as_bytes()),"{input}");
            }
        }
    }
    for (i,&v) in r::TEXT_STYLE_BODIES.iter().enumerate(){assert_eq!(k::sc_table_number(2,i as _,0).unwrap(),v);}
    for (i,(name,ramp)) in r::LENGTH_RAMPS.iter().enumerate(){
        field(b"lengthRamps",i,0,name);
        for (j,&v) in ramp.iter().enumerate(){assert_eq!(k::sc_table_number(3,i as _,j as _).unwrap(),v);}
    }
    use r::metrics::{self,Column::*};
    let cols=[Web,Ios,Mac,Neutral,Material,Terminal];
    for (i,t) in r::TEXT_STYLES.iter().enumerate(){
        for (j,s) in [t.name,t.alias,t.ios,t.macos].into_iter().enumerate(){field(b"textStyles",i,j,s);}
        for (mode,values) in [(4,t.sizes),(5,t.ios_pitches)]{
            for (j,&v) in values.iter().enumerate(){assert_eq!(k::sc_table_number(mode,i as _,j as _).unwrap(),v);}
        }
        for (j,v) in t.leadings.into_iter().enumerate(){
            let x=k::sc_table_number(6,i as _,j as _).unwrap();
            assert_eq!(x.is_finite().then_some(x),v);
        }
        for c in cols{assert_eq!(k::sc_text_style_weight(i as _,c as _).unwrap(),metrics::text_style_weight(i as _,c) as u32);}
        for root in [0.,12.,15.,17.,18.55,35.5,54.]{assert_eq!(k::sc_text_style_size(i as _,root).unwrap(),metrics::text_style_size(i as _,root));}
    }
    use r::MetricValue::*;
    for (i,m) in r::METRICS.iter().enumerate(){
        field(b"metrics",i,0,m.name);
        let name=format!("-exact-{}",m.name);
        assert_eq!(k::sc_named(name.as_bytes()).unwrap(),metrics::named(&name).map_or(u32::MAX,|_|i as u32));
        for c in cols {
            let (tag,f,s)=match metrics::value(m,c){Number(n)=>(0,n,""),Text(s)=>(1,0.,s),Em(n)=>(2,n,""),Rem(n)=>(3,n,"")};
            let mut num=[0.0];
            let info=k::sc_metric(i as _,c as _,&mut num,&mut buf).unwrap();
            assert_eq!(info,tag|((m.kind as u32+4*m.length as u32)<<8)|((s.len() as u32)<<16),"{} {c:?}",m.name);
            assert_eq!(num[0].to_bits(),f.to_bits(),"{} {c:?}",m.name);
            assert_eq!(&buf[..s.len()],s.as_bytes());
        }
    }
    for (i,role) in r::ROLE_KEYS.iter().enumerate(){
        for (j,items) in [[role.role].as_slice(),role.member_roles,role.member_tags].into_iter().enumerate(){
            for (l,s) in items.iter().enumerate(){
                let n=k::sc_role_text(i as _,j as _,l as _,&mut buf).unwrap();
                assert_eq!(&buf[..n as usize],s.as_bytes());
            }
        }
    }
    for (i,c) in r::CONTROLS.iter().enumerate(){
        for (j,s) in [Some(c.control),c.state,Some(c.parameter)].into_iter().chain(c.hosts.iter().map(|x|Some(x.1))).enumerate(){
            let n=k::sc_control_field(i as _,j as _,&mut buf).unwrap();
            assert_eq!((n!=u32::MAX).then(||&buf[..n as usize]),s.map(str::as_bytes));
        }
    }
    for (i,row) in r::SCALE.iter().enumerate(){
        field(b"scale",i,0,row.name);
        for (j,cell) in [row.ios,row.macos,row.neutral,row.material,row.terminal].iter().enumerate(){
            use r::ScaleSource::*;
            let (name,why)=match cell.source {Stretch{metric,why}=>(Some(metric),Some(why)),Measured(s)|Metric(s)|Guideline(s)=>(Some(s),None),_=>(None,None)};
            for (reason,s) in [(false,name),(true,why)]{
                let n=k::sc_scale_text(i as _,j as _,reason,&mut buf).unwrap();
                assert_eq!((n!=u32::MAX).then(||&buf[..n as usize]),s.map(str::as_bytes));
            }
        }
    }
    macro_rules! css {($t:ident)=>{for bits in 0..=255u8 {
        let n=k::sc_keywords_css(stringify!($t).as_bytes(),bits as _,&mut buf).unwrap();
        assert_eq!(&buf[..n as usize],r::$t::css(bits).as_bytes());
    }}}
    css!(SafeArea);css!(SafeAreaEdges);css!(FontVariantNumeric);css!(FontVariantLigatures);
    for family in ["NodeType","PropId","OpCode","StyleId"] {
        let mut names=[0;16384];
        let count=k::sc_pack(family.as_bytes(),&mut names,&mut ends).unwrap() as usize;
        let mut start=0;
        for (id,&end) in ends[..count].iter().enumerate(){
            let n=k::sc_name(family.as_bytes(),id as _,&mut buf).unwrap();
            if n!=u32::MAX{assert_eq!(&names[start..end as usize],&buf[..n as usize]);}
            else {assert_eq!(start,end as usize);}
            start=end as usize;
        }
    }
    println!("tables 1440 metric cells, 45 scale sources, 11 text styles, 1024 keyword masks, 1176 symbol lookups, 36 materials, 44 colors, 12 button styles, 19 controls, 3 roles, 4 packed vocabularies");
}
