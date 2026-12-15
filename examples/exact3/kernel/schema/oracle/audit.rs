// Additional differential cases from the independent audit. The K predicates
// compare values and publication, including the sign bit of zero.
use super::{r,lit,row,features};
use r::*;
use std::{borrow::Cow,hash::Hasher};

pub fn record(){
    text_cases();
    lookup_cases();
    for s in ["","a","\u{ad}","a\u{ad}b","\u{ad}\u{ad}","\u{10ffff}\u{ad}"] {
        for h in Hyphens::ALL {
            let v=h.shown(Cow::Borrowed(s));
            row("shown",format!("sc_check_shown(h:{},s:{},changed:{},expect:{})",h as u32,lit(s),matches!(v,Cow::Owned(_)),lit(&v)));
        }
    }
    for align in ScrollSnapAlign::ALL {for vertical in [false,true]{
        row("along",format!("sc_along(value:{},vertical:{vertical})=={}",align as u32,align.along(vertical).map_or(u32::MAX,|v|v as u32)));
    }}
    for (s,x) in [("",0),("a",1),("rust",u64::MAX),("🌱",1<<63),("\0abc",0x123456789abcdef0)]{
        let mut h=IdHasher::default();h.write(s.as_bytes());
        let a=h.finish();h.write_u64(x);
        let b=h.finish();h.write_u32(0x9abc);h.write_usize(42);
        row("hash",format!("sc_check_hash(s:{},x:{x},bytes:{a},word:{b},end:{})",lit(s),h.finish()));
    }
    for n in [0,1,7,8,9,12] {
        let v:Vec<_>=(0..n).map(|i|(0x77676874+(i%3),f32::from_bits([0x80000000,1,0x3f800000,0x7fc01234][i as usize%4]))).collect();
        let result=FontVariations::from_axes(&v);
        let bytes=result.axes().iter().flat_map(|(t,f)|t.to_le_bytes().into_iter().chain(f.to_bits().to_le_bytes())).map(|b|format!("\\x{b:02x}")).collect::<String>();
        row("axes",format!("sc_check_axes(n:{n},answer:b\"{bytes}\")"));
    }
    for s in [r"'\000063v05'",r"'\000063 v05'",r"'\0000630v05'",r"'\110000abc'",r"'\d800abc'",r"'\000020xxx'",r"'\000041bcd' 65535",r"'\000041bcd' 65536"] { features(s,false); }
    let mut mask=StyleMask::ALL;
    for id in [StyleId::Width,StyleId::Height,StyleId::FontSize,StyleId::FontStyle,StyleId::Width] {
        mask.clear(id);
        row("clear",format!("sc_check_clear(id:{},has:{})",id.bit(),mask.has(id)));
    }
    for (mode,list) in [(0,bars::TIME_FORMATS),(1,&CONTROL_HOSTS[..])]{
        for i in 0..list.len()+2 {
            row("labels",format!("sc_check_label(mode:{mode},id:{i},found:{},s:{})",i<list.len(),lit(list.get(i).copied().unwrap_or(""))));
        }
    }
    for s in ["icon||0 0 1 1|M0 0Z|template.svg","icon||0 0 1 1||asset.svg","icon|key|view|d|svg","icon||||","icon|||d|"]{
        let icon=Icon::parse(s).unwrap();
        for (op,value) in [(5,icon.apple_template()),(6,icon.apple_asset())]{
            symbol_case(s,0,op,value);
        }
    }
    for s in ["back","chevron.backward","chevron_left","sf/xmark","more","heart","unknown",""]{
        symbol_case(s,0,7,symbol_role(s));
        for (p,name) in [(1,"fluent"),(2,"material")]{
            let g=symbol_glyph(s,name);
            symbol_case(s,p,10,g.map(|v|v.0));
            row("symbol_fields",format!("sc_check_fill(s:{},platform:{p},answer:{})",lit(s),g.map_or(u32::MAX,|v|v.1 as u32)));
        }
    }
    for code in [0,1,2,3,4,255,256,0x3fff,u16::MAX]{
        let (a,b,c)=ScrollEdgeEffect::unpack_style(code);
        row("scroll_edge",format!("sc_check_unpack(code:{code},a:{a},b:{b},c:{c})"));
    }
    for s in ["","large","100%","0","1%","101%","fit-content","1e309","0.0001"]{
        row("detents",format!("sc_detent_word({})=={}",lit(s),detents::detent_word(s)));
    }
    for pair in [["medium","large"],["large","medium"],["50%","medium"],["20","21"],["50%","20"]]{
        let index=detents::detent_out_of_order(&pair).map_or(u32::MAX,|_|1);
        row("detents",format!("sc_check_order(s:{},split:{},answer:{index})",lit(&pair.concat()),pair[0].len()));
    }
    use paint_order::*;
    let children=[Child{own:Own{positioned:true,stacks:false,policy:false,outside:false,z:None},isolated:false,potentials:Potentials::default()},
                  Child{own:Own{positioned:false,stacks:false,policy:false,outside:false,z:Some(4)},isolated:false,potentials:Potentials::default()}];
    for n in 0..=2{
        let p=potentials(&children[..n]);
        row("paint_order",format!("sc_check_potentials(n:{n},answer:{})",p.z as u32+2*p.level0 as u32));
    }
    let placed=Placed{isolated:true,rank:rank(&Own{positioned:false,stacks:false,policy:false,outside:false,z:None},true),policy:true};
    row("paint_order",format!("sc_check_placed(zmax:{},rank:{})",Z_MAX,placed.rank));
    for (name,a) in [("SHOW",DialogAction::Show),("HIDE",DialogAction::Hide),("TOGGLE",DialogAction::Toggle),("SHOW_MODAL",DialogAction::ShowModal),("CLOSE",DialogAction::Close)] {
        row("enums",format!("SC_{name}=={}",a as u32));
    }
}

fn symbol_case(s:&str,platform:u32,op:u32,v:Option<&str>){
    row("symbol_fields",format!("sc_check_symbol(s:{},platform:{platform},op:{op},found:{},answer:{})",lit(s),v.is_some(),lit(v.unwrap_or(""))));
}

fn text_cases(){
    for s in ["","markdown","Markdown"," markdown","markdown\0","text"]{
        row("markup",format!("sc_markup({})=={}",lit(s),Markup::from_prop(Some(s)) as u32));
    }
    row("markup",format!("sc_eq(a:SC_INLINE_BOX_TEXT,b:{})",lit(INLINE_BOX_TEXT)));
    for (x,y) in [(0.,0.),(-0.,2.),(-1.,3.),(2.,-1.),(1.,2.),(f32::INFINITY,4.),(1.,f32::NAN)]{
        let offer=Offer::definite(x,y);
        row("offer",format!("sc_check_offer(x:{},y:{},finite:{},max_ok:{})",x.to_bits(),y.to_bits(),offer.is_finite(),Offer::MAX_CONTENT.is_finite()));
        for baseline in [None,Some(-1.),Some(0.),Some(f32::NAN),Some(2.)] {
            let m=TextMetrics{width:x,height:y,first_baseline:baseline,pending:true};
            row("validity",format!("sc_check_metrics(x:{},y:{},present:{},base:{},valid:{})",x.to_bits(),y.to_bits(),baseline.is_some(),baseline.unwrap_or_default().to_bits(),m.is_valid()));
        }
    }
    let font=|id,size|ControlFont{family:"system".into(),family_id:id,size,weight:400,style:FontStyle::Normal};
    for (mask,size) in [(0,0.),(15,12.),(1,-1.),(2,f32::NAN),(4,f32::INFINITY),(8,0.),(5,0.5)]{
        let controls=ControlTextStyles{field:font(11,size),textarea:font(12,14.),button:font(13,13.)};
        let opt=|i:u16|if mask&(1i32<<i)!=0{Some(font(i+1,size))}else{None};
        let buttons=ButtonFonts{mini:opt(0),small:opt(1),medium:opt(2),large:opt(3)};
        for kind in ControlSize::ALL {
            let got=buttons.get(kind).map_or(u32::MAX,|f|u32::from(f.family_id));
            let chosen=controls.button_font(kind,Some(&buttons));
            row("buttons",format!("sc_check_buttons(mask:{mask},size:{},kind:{},controls_ok:{},buttons_ok:{},got:{got},chosen:{})",size.to_bits(),kind as u32,controls.is_valid(),buttons.is_valid(),chosen.family_id));
        }
    }
    let init=TextStyle::initial();
    let p=Paragraph::initial(init);
    let defaults=[p.markup as u8,p.direction as u8,p.text_align as u8,p.text_overflow as u8,p.overflow_wrap as u8,p.white_space as u8,p.text_wrap_style as u8,p.hyphens as u8,p.text_box_trim as u8,p.text_box_edge as u8,init.font_style as u8,init.font_optical_sizing as u8];
    row("style",format!("sc_check_defaults(s:{},size:{},weight:{},stretch:{},clamp:{},indent:{})",lit(std::str::from_utf8(&defaults).unwrap()),init.font_size.to_bits(),init.font_weight,init.font_stretch.to_bits(),p.line_clamp,p.text_indent.to_bits()));
    for scale in [0.,0.5,1.,2.,-1.] {
        for line in [None,Some(0.),Some(18.)] {
            let v=TextStyle{line_height:line,letter_spacing:-1.5,..init}.scaled(scale);
            let run=TextRun::new("xé",v);
            let text:&str=run.as_ref();
            row("style",format!("sc_check_run(scale:{},has_line:{},line:{},size:{},scaled:{},spacing:{},text:{},empty:{})",scale.to_bits(),line.is_some(),line.unwrap_or_default().to_bits(),v.font_size.to_bits(),v.line_height.unwrap_or_default().to_bits(),v.letter_spacing.to_bits(),lit(text),run.edges.is_empty()));
        }
        for (a,b) in [(0.,0.),(2.,-3.),(0.,1.),(1.,0.)]{
            let edges=InlineEdges{start:a,end:b};let v=edges.scaled(scale);
            row("style",format!("sc_check_edges(a:{},b:{},scale:{},start:{},end:{},empty:{})",a.to_bits(),b.to_bits(),scale.to_bits(),v.start.to_bits(),v.end.to_bits(),v.is_empty()));
        }
    }
}

fn lookup_cases(){
    use metrics::{self,Column::*};
    let mut codecs=std::collections::BTreeSet::new();
    for id in StyleId::ALL {
        let variant=format!("{:?}",id.codec());
        if codecs.insert(variant.clone()){
            row("descriptor",format!("sc_check_descriptor(id:{},expected:{})",id.bit(),lit(&variant)));
        }
    }
    for (id,m) in METRICS.iter().enumerate() {
        if matches!(m.kind,MetricKind::Number) || [m.web,m.ios,m.macos,m.neutral,m.material,m.terminal].iter().any(|v|matches!(v,MetricValue::Em(_)|MetricValue::Rem(_))){
            for c in [Web,Ios,Mac,Neutral,Material,Terminal]{
                let v=metrics::number_in(id,c);
                row("number",format!("sc_check_number(id:{id},col:{},found:{},bits:{})",c as u32,v.is_some(),v.unwrap_or_default().to_bits()));
            }
        }
    }
    for id in [0,1,43,44,45,255]{
        let v=metrics::role_of(id);
        row("role_of",format!("sc_check_role(id:{id},found:{},name:{})",v.is_some(),lit(v.map_or("",|r|r.name))));
    }
    for s in ["-exact-heading-title-weight","-exact-unknown","-exact-list-row-inset","heading-title-weight"]{
        let id=metrics::named(s).map_or(u32::MAX,|v|METRICS.iter().position(|x|x.name==v.name).unwrap() as u32);
        row("named",format!("sc_named({})=={id}",lit(s)));
    }
    for c in [Web,Ios,Mac,Neutral,Material,Terminal]{
        row("weights",format!("sc_text_style_weight(id:4,column:{})=={}",c as u32,metrics::text_style_weight(4,c)));
    }
    row("weights",format!("SC_BUTTON_WIDTH=={:?} and SC_BUTTON_HEIGHT=={:?} and SC_INSET_CURRENT_RGBA=={} and SC_INSET_DEFAULT_SHADOWED_RGBA=={}",metrics::BUTTON_DEFAULT_SIZE.0,metrics::BUTTON_DEFAULT_SIZE.1,metrics::INSET_CURRENT_RGBA,metrics::INSET_DEFAULT_SHADOWED_RGBA));
    for node in NodeType::ALL {
        let v=node.default_object_size();
        let ((w,h),flag)=v.unwrap_or_default();
        row("node_fields",format!("sc_check_node(id:{},tag:{},svg:{},found:{},w:{},h:{},flag:{})",node as u32,lit(node.svg_tag().unwrap_or("")),node.svg_tag().is_some(),v.is_some(),w.to_bits(),h.to_bits(),flag as u32));
    }
    for id in [37,38,39,255]{
        row("node_edge",format!("(sc_node({id})!=SC_NONE)=={}",NodeType::from_wire(id).is_some()));
    }
    for style in [StyleId::Height,StyleId::Width,StyleId::AlignItems,StyleId::MinHeight,StyleId::JustifyContent,StyleId::BorderRadiusTopLeft]{
        let mask=StyleMask::of(style);
        row("boxes",format!("sc_check_box(id:{},plain:{},column:{},subtitle:{})",style.bit(),bars::authored_row_box(mask,false),bars::authored_row_box(mask,true),bars::authored_subtitle_box(mask)));
    }
}
