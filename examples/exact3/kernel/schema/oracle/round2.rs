// Compare the same fields as the native table differential through K replay.
use super::{r::*,row,lit,features};

fn string(group:&str,op:u32,id:usize,col:usize,i:usize,key:&str,answer:Option<&str>){
    row(group,format!("sc_check_string(op:{op},id:{},col:{},i:{},key:{},text:{},found:{})",
        id as u32,col as u32,i as u32,lit(key),lit(answer.unwrap_or("")),answer.is_some()));
}

pub fn record(){
    for s in ["'\x1fabc' 1","' abc' 1","'~abc' 1","'\x7fabc' 1","'\u{80}ab' 1"] {features(s,true);}
    for s in ["back","heart","sf/xmark","unknown"] {
        let answer=Icon::parse(s).and_then(|icon|icon.apple_asset());
        row("asset",format!("sc_check_symbol(s:{},platform:0,op:6,found:{},answer:{})",lit(s),answer.is_some(),lit(answer.unwrap_or(""))));
    }
    for s in ["w 1deg","x 1deg","y 1deg","z 1deg","{ 1deg","1deg w","W 45","10deg Z","1 2 3 0.1turn"] {
        let v=rotation::parse(s);
        let ([x,y,z],a)=v.unwrap_or_default();
        row("axis_letter",format!("sc_replay_rotation(s:{},ok:{},x:{},y:{},z:{},angle:{})",lit(s),v.is_some(),x.to_bits(),y.to_bits(),z.to_bits(),a.to_bits()));
    }
    let [(a,b),(c,d)]=gradient::line([0.,0.],[-1.,1.],true);
    row("gradient",format!("sc_replay_line(w:0.0,h:0.0,corner:true,a:{},b:{},c:{},d:{})",a.to_bits(),b.to_bits(),c.to_bits(),d.to_bits()));

    use metrics::Column::*;
    let mut kinds=std::collections::BTreeSet::new();
    for (id,m) in METRICS.iter().enumerate(){
        if kinds.insert((m.kind as u32,m.length)){
            let name=format!("-exact-{}",m.name);
            row("named",format!("sc_named({})=={}",lit(&name),metrics::named(&name).map_or(u32::MAX,|_|id as u32)));
        }
        for col in [Web,Ios,Mac,Neutral,Material,Terminal] {
            use MetricValue::*;
            let (tag,x,text)=match metrics::value(m,col) {
                Number(x)=>(0,x,""),Text(s)=>(1,0.,s),Em(x)=>(2,x,""),Rem(x)=>(3,x,"")
            };
            let info=tag|((m.kind as u32+4*m.length as u32)<<8)|((text.len() as u32)<<16);
            row("metric_value",format!("sc_check_cell(id:{id},col:{},info:{info},bits:{},text:{})",col as u32,x.to_bits(),lit(text)));
        }
    }
    for p in PropId::ALL {
        if let Some((_,words))=p.svg_attribute_length_spec(){
            for i in 0..=words.len(){string("length_keyword",0,p as _,0,i,"",words.get(i).copied());}
        }
        if let Some((names,why))=p.image_hint(){
            row("prop",format!("sc_prop({})=={}",p as u32,p.kind() as u32|((p.affects_measure() as u32)<<2)|((p.styleable() as u32)<<3)));
            for (j,name) in names.iter().enumerate(){string("prop",6,p as _,0,j,"",Some(name));}
            string("prop",6,p as _,0,usize::MAX,"",Some(why));
        }
    }
    macro_rules! css {($t:ident)=>{for bits in [0,1,2,3,5,7,15,31,63,127,255u8] {
        string("keyword_css",1,0,0,bits as _,stringify!($t),Some(&$t::css(bits)));
    }}}
    css!(SafeArea);css!(SafeAreaEdges);css!(FontVariantNumeric);css!(FontVariantLigatures);
    for (id,v) in ROLE_KEYS.iter().enumerate(){
        for (col,words) in [[v.role].as_slice(),v.member_roles,v.member_tags].into_iter().enumerate(){
            for (j,w) in words.iter().enumerate(){string("role_fields",2,id,col,j,"",Some(w));}
        }
    }
    for (id,c) in CONTROLS.iter().enumerate(){
        for (j,v) in [Some(c.control),c.state,Some(c.parameter)].into_iter().chain(c.hosts.iter().map(|x|Some(x.1))).enumerate(){
            string("control_fields",3,id,j,0,"",v);
        }
    }
    for (id,v) in SCALE.iter().enumerate(){
        for (col,c) in [v.ios,v.macos,v.neutral,v.material,v.terminal].into_iter().enumerate(){
            use ScaleSource::*;
            let (a,b)=match c.source {Stretch{metric,why}=>(Some(metric),Some(why)),Measured(s)|Metric(s)|Guideline(s)=>(Some(s),None),_=>(None,None)};
            string("scale_fields",4,id,col,0,"",a);
            string("scale_fields",4,id,col,1,"",b);
        }
    }
    for (key,values,col) in [("ariaRoles",ARIA_ROLES,usize::MAX),("materials",MATERIALS,0),("buttonStyles",BUTTON_STYLES,0)]{
        row("table",format!("sc_table_count({})=={}",lit(key),values.len()));
        for id in [0,values.len()-1]{
            let name=values[id];
            string("table",5,id,col,0,key,Some(name));
            row("table",format!("sc_table_find(table:{},key:{})=={id}",lit(key),lit(name)));
        }
    }
    for (id,name) in MATERIALS.iter().enumerate().take(2){
        let m=material(name).unwrap();
        for (mode,v) in [m.blur,m.saturate].into_iter().enumerate(){
            row("table",format!("f32_to_bits(sc_table_number(mode:{mode},id:{id},col:0))=={}",v.to_bits()));
        }
    }
    for (i,p) in PropId::ALL.into_iter().enumerate().take(5) {
        row("prop",format!("sc_id(family:b\"PropId\",i:{i})=={}",p as u32));
        string("prop",8,p as _,0,0,"PropId",Some(p.name()));
        string("prop",9,0,0,0,p.name(),Some(&format!("{p:?}")));
    }
    let mut seen=[false;3];
    for s in StyleId::ALL {
        for (mode,values) in [s.capability().as_slice(),s.enum_names(),s.refused_enum_names()].into_iter().enumerate(){
            if seen[mode]||values.is_empty(){continue}
            seen[mode]=true;
            for (j,v) in values.iter().enumerate(){
                string("style_fields",7,s as _,mode,j,"",Some(v));
                if mode==1{row("style_fields",format!("sc_enum_from_name(id:{},s:{})=={}",s as u32,lit(v),s.enum_from_name(v).map_or(u32::MAX,u32::from)));}
            }
        }
    }
    let (a,b)=(StyleMask::LAYOUT,StyleMask::TEXT);
    for (op,v) in [a.intersect(b),a.union(b),a.minus(b)].into_iter().enumerate(){
        let data=v.words.iter().flat_map(|x|x.to_le_bytes()).map(|b|format!("\\x{b:02x}")).collect::<String>();
        row("algebra",format!("sc_mask_answer(op:{op},count:{},expected:b\"{data}\")",v.count()));
    }
}
