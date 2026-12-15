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
    for s in ["1e+2deg","1e-2deg","1e2deg","1.e2deg","20deg xx","w 1deg","x 1deg","y 1deg","z 1deg","{ 1deg","1deg w","W 45","10deg Z","1 2 3 0.1turn"] {
        let v=rotation::parse(s);
        let ([x,y,z],a)=v.unwrap_or_default();
        row("axis_letter",format!("sc_replay_rotation(s:{},ok:{},x:{},y:{},z:{},angle:{})",lit(s),v.is_some(),x.to_bits(),y.to_bits(),z.to_bits(),a.to_bits()));
    }
    let [(a,b),(c,d)]=gradient::line([0.,0.],[-1.,1.],true);
    row("gradient",format!("sc_replay_line(w:0.0,h:0.0,corner:true,a:{},b:{},c:{},d:{})",a.to_bits(),b.to_bits(),c.to_bits(),d.to_bits()));

    let [(a,b),(c,d)]=gradient::line([f32::NAN,1.],[-1.,1.],true);
    let bits=|x:f32| if x.is_nan(){f32::NAN.to_bits()}else{x.to_bits()};
    row("gradient",format!("sc_replay_line(w:f32_from_bits(2143289344),h:1.0,corner:true,a:{},b:{},c:{},d:{})",bits(a),bits(b),bits(c),bits(d)));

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

pub fn sweep(){
    use paint_order::*;
    for style in ["gray","plain","bordered","clear-glass"]{
        for disabled in [true,false] {
            row("paint",format!("sc_button_policy(style:{},disabled:{disabled})=={}",lit(style),button_policy(style,disabled)));
        }
    }
    for a in [0u8,1,2,8,16,32,64,65,66,80] {
        let own=Own{positioned:a&1!=0,stacks:a&2!=0,policy:false,outside:a&8!=0,z:None};
        let p=Potentials{z:a&32!=0,level0:a&64!=0};
        let c=contribution(&Child{own,isolated:a&16!=0,potentials:p});
        row("paint_order",format!("sc_contribution(flags:{a},z:0)=={}",c.z as u32+2*c.level0 as u32));
        for b in [0u8,1,2,32,64]{
            let input=[a,b,64];
            let args=input.map(|v|(Own{positioned:v&1!=0,stacks:v&2!=0,policy:false,outside:v&8!=0,z:None},Potentials{z:v&32!=0,level0:v&64!=0}));
            let expected=decide(&args).into_iter().map(u8::from).collect::<Vec<_>>();
            row("layers",format!("sc_layers(input:{},answer:{})",lit(std::str::from_utf8(&input).unwrap()),lit(std::str::from_utf8(&expected).unwrap())));
        }
    }
    for node in [NodeType::View,NodeType::Text]{
        for tag in ["dialog",""]{
            let attrs=bars::fact::BarAttrs{node_type:Some(node),semantic_tag:Some(tag),..Default::default()};
            row("facts",format!("sc_facts(node:{},present:0,level:0,role:b\"\",kind:b\"\",tag:{},id:b\"\",bar:b\"\",back:b\"\")=={}",node as u32,lit(tag),bars::fact::from_attrs(attrs)));
        }
    }
    for p in PropId::ALL{
        if let Some((list,words))=p.svg_attribute_length_spec(){
            let mask=match words.first(){Some(&"left")=>2,Some(&"top")=>4,_=>0};
            row("node_fields",format!("sc_length_spec({})=={}",p as u32,mask+list as u32));
        }
    }
    for (id,style) in TEXT_STYLES.iter().take(2).enumerate(){
        for (col,x) in style.sizes.iter().enumerate(){
            row("table",format!("f32_to_bits(sc_table_number(mode:4,id:{id},col:{col}))=={}",x.to_bits()));
        }
    }
    for s in ["'\\63\r\nv05'","'\\63\rv05'","'\\63 \nv05'","'\\63\tv05'"]{features(s,false);}
}

pub fn precision(){
    // Long significands force exact decimal fallback and exercise both
    // sides of a halfway result, including an even subnormal tie.
    let mut samples=vec!["0.000000000000000000000001".to_owned(),
        "0.00000000000000000000000000001001".into(),
        "1.000000059604644775390625".into(),"1.000000178813934326171875".into(),
        "1.00000000000000011102230246251565404236316680908203125".into(),
        "3.1415926535897932384626433832795028841971".into(),
        "0001e38".into(),"0001e308".into(),"1000338e-23".into(),"7e-46".into(),"9e-47".into(),"9e-325".into()];
    for e in [-150,-149,-143,-135,-129]{
        for m in [1.,3.,5.,7.,11.]{
            samples.push(format!("{:.170}",m*2.0f64.powi(e)));
        }
    }
    for s in samples{
        let x=s.parse::<f32>().unwrap();
        let y=s.parse::<f64>().unwrap();
        row("decimal",format!("sc_decimal_bits(s:{},small:{},large:{})",lit(&s),x.to_bits(),y.to_bits()));
    }
    for v in [StyleId::Height,StyleId::Width,StyleId::FontSize,StyleId::Display] {
        let mut code=v.codec() as u32;
        for (j,b) in [v.admits_auto(),v.refuses_percent(),v.affects_layout(),v.affects_text(),v.inherited()].into_iter().enumerate(){
            code|=(b as u32)<<(8+j);
        }
        row("style_flags",format!("sc_style({})=={code}",v.bit()));
    }
    for (mode,mask) in [(7,StyleMask::cold()),(9,StyleMask::of(StyleId::Height))]{
        let data=mask.words.iter().flat_map(|x|x.to_le_bytes()).map(|b|format!("\\x{b:02x}")).collect::<String>();
        row("style_flags",format!("sc_mask_words(mode:{mode},id:{},expected:b\"{data}\")",StyleId::Height.bit()));
    }
}
