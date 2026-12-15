mod round2;
mod audit;
// Rust owns all expectations. Each record is an executable K predicate
// with literal input and literal answer, grouped by the source behavior.
use exact_schema as r;
fn lit(s:&str)->String {
    let mut out=String::from("b\"");
    for b in s.bytes(){
        if (32..127).contains(&b)&&b!=34&&b!=92 {out.push(b as char)}
        else {out.push_str(&format!("\\x{b:02x}"))}
    }
    out.push('"'); out
}
fn row(group:&str, expression:String) {println!("{group}\t{expression}");}
fn features(s:&str,axes:bool) {
    let mut pairs=Vec::new();
    let mut css=String::new();
    let mut error="";
    if axes {
        match r::FontVariations::parse(s) {
            Some(v)=>{css=v.css();pairs.extend(v.axes().iter().map(|&(k,x)|(k,x.to_bits())))}
            None=>error="invalid"
        }
    } else {
        match r::FontFeatures::check(s) {
            Ok(v)=>{css=v.css();pairs.extend(v.features());}
            Err(e)=>error=e
        }
    }
    let bytes=pairs.iter().flat_map(|(k,x)|k.to_le_bytes().into_iter().chain(x.to_le_bytes())).map(|b|format!("\\x{b:02x}")).collect::<String>();
    row(if axes {"font_variations"} else {"font_features"},format!("sc_replay_font(s:{},axes:{axes},pairs:b\"{bytes}\",css:{},error:{})",lit(s),lit(&css),lit(error)));
    if !css.is_empty() && css!=s {
        row(if axes {"font_variations"} else {"font_features"},format!("sc_replay_font(s:{},axes:{axes},pairs:b\"{bytes}\",css:{},error:b\"\")",lit(&css),lit(&css)));
    }
}
fn fonts(){
    for s in [
        r#""cv05" 1, 'cv11',"tnum" on, "liga" off, "salt" 3"#,"normal"," /* reset */ normal /* all */ ",r"nor\6d al",
        r#""liga" o\66 f, "calt" \4fN"#,"NORMAL","'salt' 70000",r#""\63 v05""#,r#"'\63v05'"#,r#""c\v05""#,
        "'a,bc' 2",r#"'a"bc' +2"#,r#"'a\\bc'"#,r#""cv05"/* tail */"#,r#""cv05"#,r#""tnum", "zero", "tnum" 0"#,
        "tnum 1",r#""tnu" 1"#,r#""tnums" 1"#,r#""tnum" -1"#,r#""tnum" 1.5"#,r#""tnum" yes"#,r#""tnum" \31"#,
        r#""tnum","#,r#""tnum" 1 2"#,"normal, \"tnum\"","","\"tn\num\"","\"\x1fnum\"","\"\x7fnum\"","\"tém\"",
        "'abcd' 99999999999999999999","'a\\\r\nbcd'","'abcd' /*","'\\0 123'","normal,"] {features(s,false);}
    let list=|n| (0..n).map(|i|format!("\"ss{i:02}\"")).collect::<Vec<_>>().join(", ");
    for s in [list(16),list(17),format!("{}, \"ss00\" 0",list(16))]{features(&s,false);}
    for s in [r#""wght" 650, 'wdth' 87.5,"GRAD" -50"#,"normal",r#""wght" 300, "wdth" 90, "wght" 700"#,
        "wght 650",r#""wgh" 650"#,r#""wghts" 650"#,r#""wght""#,r#""wght" x"#,r#""wght" 650,"#,"",
        "'wght' -0","'wght' 1e-40","'wght' 0.1","'wght' inf"] {features(s,true);}
    for n in [8,9] {features(&(0..n).map(|i|format!("\"ax{i:02}\" 1")).collect::<Vec<_>>().join(", "),true);}
}
fn symbols(){
    let sf=format!("sf/{}",r::symbol("back").unwrap().0);
    for s in ["icon|bubble.left|0 -960 960 960|M0 0h1Z|icons/reply.svg","icon||0 0 24 24||icons/two.svg","back",&sf,"sf/flag.checkered",
        "icon||0 0 24 24|evenodd:M0 0h4v4H0Z;M1 1h2v2H1Z|icons/ring.svg","icon||0 0 24 24|evenodd:|icons/bad.svg",
        "icon||0 0 24 24|evenodd:evenodd:M0 0|icons/bad.svg","icon||0 0 24 24|nonzero:M0 0|icons/bad.svg","chevron_left","more","menu","star-fill","icon|a|b|c|d|e",""] {
        for (i,set) in [r::SymbolSet::Web,r::SymbolSet::Fluent,r::SymbolSet::Material].into_iter().enumerate() {
            let p=r::symbol_path_in(s,set);
            let (d,v,bits)=p.map_or(("","",0),|v|(v.d,v.view_box,1+2*v.filled as u32+4*v.even_odd as u32));
            let form=r::Icon::parse(s).map(|i|i.form()).unwrap_or_default();
            row("symbols",format!("sc_replay_symbol(s:{},platform:{i},apple:{},d:{},view:{},flags:{bits},form:{})",lit(s),lit(r::apple_symbol_name(s)),lit(d),lit(v),lit(&form)));
        }
    }
}
fn main(){
    fonts();symbols();more();trees();tables();audit_trim();audit::record();round2::record();round2::sweep();round2::precision();
    for (t,a,c) in [(1,1,1),(2,2,1),(0,1,1),(1,1,0),(1,1,2),(1,3,1),(1,0,1),(1,u32::MAX as usize,1)] {
        row("confirmation",format!("sc_is_alert(texts:{t},actions:{a},cancels:{c})=={}",r::confirmation::is_alert(t,a,c)));
    }
    let lines=["This cannot be undone.".into(),"Really.".into()];
    for (label,n) in [(Some("Delete it?"),2),(None,2),(Some(""),1),(None,0),(Some("ok"),0)] {
        let (a,b)=r::confirmation::alert_text(label,&lines[..n]);
        let sizes=((a.as_ref().map_or(u32::MAX,|v|v.len() as u32) as u64)<<32)|b.as_ref().map_or(u32::MAX,|v|v.len() as u32) as u64;
        row("confirmation",format!("sc_replay_alert(label:{},lines:{},n:{n},first:{},sizes:{sizes},text:{})",lit(label.unwrap_or("")),lit(&lines[..n].concat()),lines[0].len(),lit(&(a.unwrap_or_default()+&b.unwrap_or_default()))));
    }
    use r::metrics::*;
    for v in r::NodeType::ALL {
        let f=[v.can_hold_children(),v.in_text(),v.is_text_leaf(),v.is_measured_leaf(),v.is_replaced(),v.lays_out_children(),v.scrolls_by_default(),v.is_metadata(),v.is_svg_element(),v.is_svg_shape(),v.renders(),v.is_svg_container()].into_iter().rev().fold(0u32,|a,b|2*a+b as u32);
        row("node",format!("sc_node({})=={f}",v as u32));
    }
    row("metrics",format!("sc_wire(family:b\"NodeType\",id:1)=={}",r::NodeType::from_wire(1).unwrap() as u32));
    row("metrics",format!("sc_find(family:b\"PropId\",name:b\"testId\")=={}",r::PropId::from_name("testId").unwrap() as u32));
    row("metrics",format!("sc_find(family:b\"StyleId\",name:b\"width\")=={}",r::StyleId::from_name("width").unwrap() as u32));
    row("metrics",format!("sc_computed(value:0,other:2)=={}",r::Overflow::Visible.computed(r::Overflow::Scroll) as u32));
    let mut mask=r::StyleMask::EMPTY;mask.set(r::StyleId::Width);
    row("metrics",format!("sc_replay_mask(id:0,has:{},first:{},count:{})",mask.has(r::StyleId::Width),mask.iter().next().unwrap().bit(),mask.count()));
    let id=r::metric::LIST_ROW_INSET;
    row("metrics",format!("sc_replay_length(id:{id},bits:{})",length_in(id,Column::Ios,17.,17.).unwrap().to_bits()));
    for id in [0,1,10,11,255] {for root in [0.,10.,17.,18.,54.] {
        row("metrics",format!("f32_to_bits(sc_text_style_size(id:{id},root:{root:?}))=={}",text_style_size(id,root).to_bits()));
    }}
    let mut seed=0x5ce2au32;
    for i in 0..20 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v=seed%128;
        let z=(seed as i32)%100;
        let own=r::paint_order::Own{positioned:v&1!=0,stacks:v&2!=0,policy:v&4!=0,outside:v&8!=0,z:Some(z)};
        row("paint_order",format!("sc_rank(flags:{v},z:{z})=={}",r::paint_order::rank(&own,v&16!=0)));
        let t=seed%3;let a=(seed>>8)%5;let c=(seed>>16)%3;
        row("confirmation",format!("sc_is_alert(texts:{t},actions:{a},cancels:{c})=={}",r::confirmation::is_alert(t as _,a as _,c as _)));
        let kind=["range","progress","button","date","other","radio","select","file","time","datetime-local"][i%10];
        let val=i<10;
        let k=r::ControlKind::from_parts(r::NodeType::Control,Some(kind),Some("switch"),val).unwrap();
        row("control",format!("sc_control(node:8,kind:{},role:b\"switch\",has_value:{val})=={}",lit(kind),k as u32));
        let x=(seed%101) as f32;let h=i as f32;
        let [(a,b),(c,d)]=r::gradient::line([x,h],[-1.,1.],val);
        row("gradient",format!("sc_replay_line(w:{x:?},h:{h:?},corner:{val},a:{},b:{},c:{},d:{})",a.to_bits(),b.to_bits(),c.to_bits(),d.to_bits()));
    }
    for s in ["none","x 45deg","1rad","-1.2turn Y","1 2 3 1GRAD","0 0 0 0","1.","","medium","large","100%","30% medium","0","fit-content 100%","large medium","medium 40% bad","bottom","bottom align bottom","keyboard","container","container left","auto","top top"]{
        for plan in [false,true] {
            use r::safe_area::Ignore;
            let val=if plan {Ignore::from_plan(s)} else {Ignore::parse(s)};
            row("safe_area",format!("sc_ignore(s:{},plan:{plan})=={}",lit(s),val.map_or(u32::MAX,|v|v.bits() as u32)));
        }
        use r::detents::Error::*;
        let (e,w)=match r::detents::validate(s){Ok(())=>(0,None),Err(Word(w))=>(1,Some(w)),Err(Fit)=>(2,None),Err(Order(w))=>(3,Some(w))};
        row("detents",format!("sc_replay_height(s:{},code:{e},word:{})",lit(s),lit(w.unwrap_or(""))));
        let a=r::rotation::parse(s);
        let ([x,y,z],d)=a.unwrap_or_default();
        row("rotation",format!("sc_replay_rotation(s:{},ok:{},x:{},y:{},z:{},angle:{})",lit(s),a.is_some(),x.to_bits(),y.to_bits(),z.to_bits(),d.to_bits()));
    }
}

fn more(){
    use r::*;
    for s in ["none top","normal common-ligatures","common-ligatures contextual","no-common-ligatures contextual","none","automatic","soft","hard","top soft, right hard","start automatic,left hard","top bottom soft","top soft,top hard","left none","left  right hard","end hard, top automatic","top","", "top bottom","bottom top","none top","no-common-ligatures common-ligatures","normal","common-ligatures"] {
        row("scroll_edge",format!("sc_scroll_edge({})=={}",lit(s),ScrollEdgeEffect::parse_style(s).map_or(u32::MAX,u32::from)));
        row("keywords",format!("sc_bits(family:b\"SafeAreaEdges\",s:{})=={}",lit(s),SafeAreaEdges::bits(s).map_or(u32::MAX,u32::from)));
        row("keywords",format!("sc_bits(family:b\"FontVariantLigatures\",s:{})=={}",lit(s),FontVariantLigatures::bits(s).map_or(u32::MAX,u32::from)));
    }
    for s in ["x mandatory extra","start end extra","underline line-through extra","underline","UNDERLINE LINE-THROUGH","line-through underline","none","none none","center","start end","x mandatory","y proximity","both","x","end start","end end","foo",""] {
        for (mode,id) in [TextDecorationLine::from_css(s).map(|x|x as u32),ScrollSnapType::from_css(s).map(|x|x as u32),ScrollSnapAlign::from_css(s).map(|x|x as u32)].into_iter().enumerate(){
            row("enums",format!("sc_css(mode:{mode},s:{})=={}",lit(s),id.unwrap_or(u32::MAX)));
        }
    }
    for action in TouchAction::ALL {
        row("enums",format!("sc_pans({})=={} and sc_pinch({})=={}",action as u32,action.pans() as u32,action as u32,action.pinch_zoom()));
    }
    for dir in Direction::ALL {for s in ["top ","top\tend\n","start","top end bottom","none","start start","end left",""]{
        row("enums",format!("sc_image_edges(dir:{},s:{})=={}",dir as u32,lit(s),dir.image_edges(s).unwrap_or(u32::MAX)));
    }}
    for i in 0..16 {
        let (a,b,c,d)=(i&1!=0,i&2!=0,i&4!=0,i&8!=0);
        row("bars",format!("sc_bar(none:{a},header:{b},pushed:{c},back:{d})=={}",bars::Bar::of(a,b,c,d) as u32));
    }
    for align in VerticalAlign::ALL {
        let inline=InlineBox{width:2.,height:17.,align,shift:1.5};
        let f=FontEdges{ascent:9.,descent:3.,x_height:5.};
        row("text",format!("f32_to_bits(sc_ascent(height:17.0,align:{},shift:1.5,ascent:9.0,descent:3.0,x_height:5.0))=={}",align as u32,inline.ascent(f).to_bits()));
    }
    for trim in TextBoxTrim::ALL {for edge in TextBoxEdge::ALL {
        let mut p=Paragraph::initial(TextStyle::initial());p.text_box_trim=trim;p.text_box_edge=edge;
        let (top,m)=p.trimmed(TextMetrics{width:5.,height:30.,first_baseline:Some(7.),pending:true},TextEdges{text_over:1.,cap_over:5.,ex_over:9.,alphabetic_under:20.,text_under:24.});
        row("text",format!("sc_replay_trim(trim:{},edge:{},top:{},height:{},baseline:{})",trim as u32,edge as u32,top.to_bits(),m.height.to_bits(),m.first_baseline.unwrap().to_bits()));
    }}
}
fn trees(){
    use r::bars::{*,fact::*};
    struct T(Vec<u32>,Vec<u32>);
    impl Tree for T {
        type Node=u32;
        fn facts(&self,n:u32)->u32{self.0[n as usize]}
        fn children(&self,n:u32)->Vec<u32>{
            let mut c=vec![];let mut i=n+1;
            while i<self.1[n as usize]{c.push(i);i=self.1[i as usize];}
            c
        }
    }
    fn words(v:&[u32])->String{
        format!("b\"{}\"",v.iter().flat_map(|x|x.to_le_bytes()).map(|b|format!("\\x{b:02x}")).collect::<String>())
    }
    for t in [
        T(vec![0,METADATA,HEADER,PRESS|BACK,PRESS,HEADING|(1<<LEVEL),PLAIN_TEXT,STATUS,SEARCH,TABLIST,DISABLED],vec![11,2,11,4,6,6,7,8,9,10,11]),
        T(vec![0,HEADER,STATUS,PRESS|BACK,OPENS,SEARCH],vec![6,6,3,4,5,6]),
        T(vec![0,HEADER,HEADING,HIDDEN,HEADING,LAYER,LINK,LINK],vec![8,8,3,5,5,7,7,8]),
        T(vec![NO_BAR,HEADER,HEADING,LINK,LINK],vec![5,5,3,4,5]),
        T(vec![0,HEADER,HEADING,HEADING,LAYER,NAV],vec![6,6,3,4,6,6]),
        T(vec![0,HEADER,PRESS,0],vec![4,4,3,4]),
        T(vec![0,HEADER,PRESS,BOX],vec![4,4,3,4]),
        T(vec![0,HEADER|AUTHORED,SEARCH,SEARCH],vec![4,4,3,4]),
    ] { for platform in [false,true] {for filtered in [false,true] {
        let flags=holds_heading(&t,0) as u32+2*site_header(&t,0) as u32;
        let mut d=vec![];
        if let Some(h)=if filtered{header_bar(&t,0,platform)}else{header_shape(&t,0,platform)}{
            let no=u32::MAX;
            d.extend([h.header,h.heading.unwrap_or(no),h.subtitle.unwrap_or(no),h.level,h.search.unwrap_or(no),h.segments.unwrap_or(no),h.tap.unwrap_or(no),h.leading.len() as u32,h.trailing.len() as u32,h.items.len() as u32]);
            d.extend(h.leading);d.extend(h.trailing);d.extend(h.items);
        }
        row("trees",format!("sc_replay_header(f:{},ends:{},platform:{platform},filtered:{filtered},flags:{flags},answer:{})",words(&t.0),words(&t.1),words(&d)));
    }}}
}
fn tables(){
    use r::*;
    row("schema",format!("sc_version()=={} and sc_digest()=={}",SCHEMA_VERSION,SCHEMA_DIGEST));
    for (i,m) in SCALE.iter().enumerate(){
        for (j,c) in [m.ios,m.macos,m.neutral,m.material,m.terminal].into_iter().enumerate(){
            use ScaleSource::*;
            let tag=match c.source{Metric(_)=>0,Stretch{..}=>1,Measured(_)=>2,Guideline(_)=>3,Full=>4,Terminal=>5};
            let value=match c.value{ScaleValue::Px(n)|ScaleValue::Cells(n)=>n,ScaleValue::Full=>0.};
            row("scale",format!("sc_replay_scale(id:{i},col:{j},tag:{tag},bits:{})",value.to_bits()));
        }
    }
    for (i,c) in ROLE_KEYS.iter().enumerate(){
        let flags=c.axis as u32|((c.descendants as u32)<<2)|((c.orientation as u32)<<3)|((c.wraps as u32)<<4)|((c.press as u32)<<5)|((c.ends as u32)<<6)|(c.tab_entry.map_or(0,|p|p as u32)<<8);
        row("roles",format!("sc_role_keys({i})=={flags}"));
    }
    for (i,c) in CONTROLS.iter().enumerate(){
        for (j,(f,_)) in c.hosts.iter().enumerate(){
            row("hosts",format!("sc_fidelity(id:{i},host:{j})=={}",*f as u32));
        }
    }
    for (i,c) in COLOR_ROLES.iter().enumerate(){
        row("colors",format!("sc_rgba(material:false,id:{i},col:0)=={}",c.light));
    }
    for v in [StyleId::Width,StyleId::FontStyle,StyleId::FontFeatureSettings,StyleId::Height,StyleId::BackgroundColor]{
        row("codec",format!("(sc_style({})&255)=={}",v.bit(),v.codec() as u32));
    }
    for v in NodeType::ALL {
        row("names",format!("sc_replay_name(id:{},s:{})",v as u32,lit(v.name())));
    }
    for d in Direction::ALL {for a in TextAlign::ALL{
        row("enums",format!("sc_physical(align:{},dir:{})=={}",a as u32,d as u32,a.physical(d) as u32));
    }}
    for w in WhiteSpace::ALL {row("enums",format!("sc_preserves({})=={}",w as u32,w.preserves()));}
    for t in ScrollSnapType::ALL {
        let (x,y)=t.axes();
        row("enums",format!("sc_axes({})=={} and sc_mandatory({})=={}",t as u32,x as u32+2*y as u32,t as u32,t.mandatory()));
    }
    for (i,p) in TextStyle::ROWS.iter().enumerate(){row("text",format!("SC_ROWS[{i}]=={}",p.bit()));}
    for (s,t) in [("a b C","c"),("alternate\tICON","icon"),("A  B",""),("  ","a"),("a\u{b}b","a")]{
        row("bars",format!("sc_rel_has(rel:{},token:{})=={}",lit(s),lit(t),bars::rel_has(s,t)));
    }
    for v in NodeType::ALL {
        use bars::fact::*;
        let attrs=BarAttrs{node_type:Some(v),role:Some("heading"),heading_level:Some(6),control_type:Some("search"),semantic_tag:Some("header"),id:Some("a"),back:Some("a"),press:true,..Default::default()};
        row("facts",format!("sc_facts(node:{},present:263,level:6,role:b\"heading\",kind:b\"search\",tag:b\"header\",id:b\"a\",bar:b\"\",back:b\"a\")=={}",v as u32,from_attrs(attrs)));
    }
}

fn audit_trim() {
    use r::*;
    for (trim,h,b,over,under) in [
        (TextBoxTrim::None,-0.0,-0.0,1.,24.),
        (TextBoxTrim::None,0.,0.,1.,24.),
        (TextBoxTrim::None,-1.,-1.,1.,24.),
        (TextBoxTrim::TrimBoth,30.,7.,f32::INFINITY,24.),
        (TextBoxTrim::TrimBoth,30.,7.,1.,f32::NEG_INFINITY),
        (TextBoxTrim::TrimBoth,30.,7.,f32::NAN,24.),
        (TextBoxTrim::TrimBoth,30.,7.,1.,24.),
    ] {
        let mut p=Paragraph::initial(TextStyle::initial());
        p.text_box_trim=trim;
        let (top,m)=p.trimmed(TextMetrics{width:5.,height:h,first_baseline:Some(b),pending:false},
            TextEdges{text_over:over,cap_over:0.,ex_over:0.,alphabetic_under:0.,text_under:under});
        row("trim_edge",format!("sc_audit_trim(trim:{},h:{},b:{},over:{},under:{},et:{},eh:{},eb:{})",trim as u32,h.to_bits(),b.to_bits(),over.to_bits(),under.to_bits(),top.to_bits(),m.height.to_bits(),m.first_baseline.unwrap().to_bits()));
    }
}
