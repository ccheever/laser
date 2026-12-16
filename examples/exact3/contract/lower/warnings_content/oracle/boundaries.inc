// Run against both original Rust and the live K replacement. Two RGB
// triplets per coefficient straddle white's 3:1 threshold.
#[test]
fn wc_boundaries(){
    for (rgb,want) in [("04a4b7",true),("059fdc",true),("04a4b8",false),
                       ("ff28ff",true),("ff29fe",false),("a6961b",true),("a8952c",false)] {
        let color=format!("#{rgb}");
        for (a,b) in [(&color[..],&color[..]),("black",&color[..]),(&color[..],"black")]{
            let raw=format!("light-dark({a}, {b})");
            assert_eq!(contrast::dark_accent_fill(&Expr::Str(raw.clone(),span(1))),want,"{raw}");
        }
    }
    for (s,want) in [("light-dark(x,y,)",None),("light-dark(x,y)",Some(("x","y"))),
                     ("light-dark(x,)",None),("light-dark(x),y)",Some(("x)","y")))] {
        assert_eq!(contrast::split_light_dark(s),want);
    }
    for state in ["disabled","checked","active"] {
        let read=if state=="active"{"press"}else{state};
        for (a,b) in [(10,20),(20,10)] {
            for supplied in [false,true] {
                let mut attrs=vec![attr(3,":active cursor",""),attr(a,&format!(":{state} opacity"),""),
                                   attr(b,&format!(":{state} color"),"")];
                if supplied {attrs.push(attr(4,read,"#"));}
                let mut out=vec![];
                states::dead(&[el(1,"box",attrs,vec![])],&mut out);
                assert_eq!(out.len(),usize::from(!supplied));
                if !supplied {assert_eq!((out[0].id,out[0].span),("lower-state-dead",span(a)));}
            }
        }
    }
    for id in ["","x"] {
        for href in ["","#","#x","x"] {
            let target=el(2,"g",vec![attr(3,"id",id)],vec![el(4,"foreignObject",vec![],vec![])]);
            // attr(...,"#") constructs a binding. This must be a literal.
            let link=Attr{value:Expr::Str(href.into(),span(6)),..attr(6,"href","")};
            let mut out=vec![];
            svg::use_foreign_object(&[el(1,"svg",vec![],vec![el(5,"use",vec![link],vec![]),target])],&mut out);
            assert_eq!(out.len(),usize::from(href.strip_prefix('#')==Some(id)));
            if !out.is_empty() {assert_eq!((out[0].id,out[0].span),("lower-svg-use-foreign-object",span(5)));}
        }
    }
    let mut out=vec![];
    miswiring::navigation_split("main",&[attr(6,"navigationSplit","none")],false,true,true,&mut out);
    assert_eq!((out[0].id,out[0].span),("lower-navigation-split",span(6)));
}
#[test]
fn part_cases(){
    let source="component App:\n  view:\n    text \"x\"\n";
    let base=contract_syntax::parse(source).unwrap();
    let mut checked=contract_types::check(&base,crate::tags::style).unwrap();
    let mut file=base.clone();
    let call=|name:&str,label:&str| Node::Use{name:name.into(),args:vec![attr(1,"label",label)],children:vec![],span:span(3)};
    for (name,props) in [
        ("RoundButton","label tint press disabled testId"),
        ("EmptyState","symbol title message"),
        ("SummaryCard","label value detail progress symbol"),
    ] {
        let mut part=file.components[0].clone();
        part.name=name.into();
        part.props=props.split(' ').map(|s|contract_syntax::Param{name:s.into(),ty:None,span:span(4)}).collect();
        file.components.push(part);
    }
    file.components[0].view=vec![
        call("RoundButton","1234567"),call("RoundButton","\u{2003}1234567é\n"),
        call("RoundButton","#"),call("EmptyState",""),call("SummaryCard",""),
    ];
    for style in ["none","inset-grouped","grouped","plain","other"] {
        for bg in ["transparent","white"] {
            file.components[0].view.push(el(4,"list",vec![attr(5,"listStyle",style)],
                vec![when(el(6,"section",vec![attr(7,"background-color",bg)],
                vec![call("SummaryCard",""),call("EmptyState","")]))]));
        }
    }
    checked.file=&file;
    parts::round_button_label(&checked);
    let empty=parts::empty_state_in_list(&checked);
    assert_eq!((empty[0].id,empty[0].span),("lower-empty-state-in-list",span(3)));
    let cards=parts::summary_card_in_list(&checked);
    assert_eq!((cards[0].id,cards[0].span),("lower-summary-card-in-list",span(3)));
    for enabled in [true,false]{
        let mut grouped=file.clone();
        let a=Attr{value:Expr::Bool(enabled,span(9)),..attr(9,"virtualized","")};
        grouped.components[0].view=vec![el(4,"list",vec![attr(5,"listStyle","plain"),a],
            vec![el(6,"section",vec![],vec![call("SummaryCard","")])])];
        let mut job=contract_types::check(&base,crate::tags::style).unwrap();
        job.file=&grouped;
        assert_eq!(parts::summary_card_in_list(&job).len(),usize::from(!enabled));
    }
    for (outer,inner,warns) in [("transparent","white",false),("white","transparent",true),
                                ("white","white",true),("transparent","transparent",false)]{
        let mut nested=file.clone();
        let section=|i,bg:&str,child|el(i,"section",vec![attr(i,"background-color",bg)],vec![child]);
        nested.components[0].view=vec![el(4,"list",vec![attr(5,"listStyle","inset-grouped")],
            vec![section(6,outer,section(8,inner,call("SummaryCard","")))])];
        let mut job=contract_types::check(&base,crate::tags::style).unwrap();
        job.file=&nested;
        let rows=parts::summary_card_in_list(&job);
        assert_eq!(rows.len(),usize::from(warns));
        if warns {assert_eq!((rows[0].id,rows[0].span),("lower-summary-card-in-list",span(3)));}
    }
}

// Go through the public entry, including parsing and type checking. Text
// between holes may have zero bytes and still separate two pieces.
#[test]
fn sound_separators(){
    for (expr,shown) in [
        (r#""assets/" + x + "" + y + ".wav""#,"assets/${…}${…}.wav"),
        (r#""assets/" + x + "" + "" + y + ".wav""#,"assets/${…}${…}.wav"),
        (r#""assets/" + x + ("" + y) + ".wav""#,"assets/${…}${…}.wav"),
        (r#""assets/" + x + y + ".wav""#,"assets/${…}.wav"),
        (r#""assets/" + x + "-" + y + ".wav""#,"assets/${…}-${…}.wav"),
        (r#""assets/" + x + "" + y + "" + x + ".wav""#,"assets/${…}${…}${…}.wav"),
    ]{
        let source=format!("fn p(x: string, y: string) -> string = {expr}\ncomponent App:\n  view:\n    text \"ok\"\n");
        let file=contract_syntax::parse(&source).unwrap();
        for declared in [None,Some("other.wav"),Some("assets/a-b.wav")] {
            let mut input=file.clone();
            if let Some(path)=declared{
                input.sounds.push(contract_syntax::SoundDecl{source:path.into(),span:span(8)});
            }
            let mut checked=contract_types::check(&file,crate::tags::style).unwrap();
            checked.file=&input;
            let actual=crate::warnings(&checked);
            let sounds:Vec<_>=actual.iter().filter(|e|e.id=="lower-sound-undeclared").collect();
            assert_eq!(sounds.len(),usize::from(declared!=Some("assets/a-b.wav")),"{expr} {declared:?}");
            if let Some(e)=sounds.first(){
                assert_eq!(e.span,input.fns[0].body.span());
                assert!(e.message.starts_with(&format!("`{shown}` builds a sound's path")),"{e:?}");
                if declared.is_some(){assert!(e.message.contains(&format!("fits `{}`",shown.replace("${…}","*"))));}
            }
        }
    }
}

#[test]
fn boolean_hidden_and_swipe_order(){
    for child in [Node::Children{span:span(1)},Node::Use{name:"Title".into(),args:vec![],children:vec![],span:span(2)}]{
        assert!(names::refusals(&[el(3,"button",vec![],vec![child])]).is_empty());
    }
    for name in ["z","az9","a9","a:","a{"]{
        let mut out=vec![];
        miswiring::image_source(Some(&Expr::Str(name.into(),span(1))),true,&mut out);
        assert_eq!(out.len(),usize::from(!matches!(name,"a:"|"a{")));
    }
    for hidden in [false,true]{
        let a=Attr{value:Expr::Bool(hidden,span(5)),..attr(5,"aria-hidden","")};
        let warnings=names::refusals(&[el(3,"button",vec![a],vec![])]);
        assert_eq!(warnings.len(),usize::from(!hidden));
        if !hidden{assert_eq!((warnings[0].id,warnings[0].span),("lower-control-unnamed",span(3)));}
    }
    let inner=el(4,"button",vec![attr(4,"id","delete")],vec![]);
    let row=el(3,"box",vec![attr(3,"id","row")],vec![inner]);
    let sibling=el(5,"button",vec![attr(5,"id","delete")],vec![]);
    for (children,inside) in [(vec![row.clone(),sibling.clone()],true),(vec![sibling,row],false)]{
        for wildcard in [false,true]{
            let mut trailing=attr(2,"swipeTrailing","delete");
            if wildcard{
                let hole=contract_syntax::TemplatePart::Expr(Expr::Ident("action".into(),span(2)));
                trailing.value=Expr::Template(vec![hole],span(2));
            }
            let mut out=vec![];
            miswiring::swipe(&[attr(1,"swipeContent","row"),trailing],&children,true,&mut out);
            assert_eq!(out.len(),usize::from(!wildcard || !inside));
            if !out.is_empty(){assert_eq!((out[0].id,out[0].span),("lower-swipe-wiring",span(2)));}
        }
    }
}

#[test]
fn media_assignments(){
    let file=contract_syntax::parse(r#"component App:
  state clip = "assets/init.wav"
  action reset:
    clip = "assets/reset.wav"
  view:
    text clip
"#).unwrap();
    let mut checked=contract_types::check(&file,crate::tags::style).unwrap();
    for tag in ["audio","video","text"]{
        for src in [Expr::Ident("clip".into(),span(9)),Expr::Str("clip".into(),span(9))]{
            let referenced=matches!(src,Expr::Ident(..)) && tag!="text";
            let mut node=el(8,tag,vec![],vec![]);
            if let Node::Element{positional,..}=&mut node{positional.push(src);}
            checked.expanded.root.view=vec![node];
            let mut out=vec![];
            sounds::undeclared(&checked,&mut out);
            assert_eq!(out.len(),if referenced {0} else {2},"{tag}: {out:?}");
        }
    }
}

#[test]
fn template_text_is_not_an_expression(){
    use contract_syntax::TemplatePart::{Text,Expr as Hole};
    let file=contract_syntax::parse("component App:\n  view:\n    text \"ok\"\n").unwrap();
    let mut checked=contract_types::check(&file,crate::tags::style).unwrap();
    let path=Expr::Template(vec![Text("assets/part.wav".into()),Hole(Expr::Ident("tail".into(),span(8))),
                                 Text(".bak".into())],span(7));
    let mut node=el(4,"text",vec![],vec![]);
    if let Node::Element{positional,..}=&mut node{positional.push(path);}
    checked.expanded.root.view=vec![node];
    let mut out=vec![];
    sounds::undeclared(&checked,&mut out);
    assert!(out.is_empty());
}

#[test]
fn component_count_bindings(){
    use contract_syntax::{Expr as E,TemplatePart as P,BinOp};
    let file=contract_syntax::parse("component App:\n  state quantity = 2\n  view:\n    text quantity\n").unwrap();
    let mut c=contract_types::check(&file,crate::tags::style).unwrap();
    let name=|n:&str,i|E::Ident(n.into(),span(i));
    let display=|operand,i|{
        let mut node=el(i,"text",vec![],vec![]);
        if let Node::Element{positional,..}=&mut node{
            positional.push(E::Template(vec![P::Expr(operand),P::Text(" cards".into())],span(i)));
        }
        node
    };
    let quantity=|i|display(name("quantity",i),i);
    let add=|i|display(E::Binary(BinOp::Add,Box::new(name("quantity",i)),Box::new(E::Number(1.,span(i))),span(i)),i);
    c.expanded.root.view=vec![quantity(2),add(3),Node::Let{name:"quantity".into(),value:E::Str("s".into(),span(4)),
        body:vec![quantity(5),add(6)],span:span(4)},quantity(7),display(name("absent",8),8)];
    for (ty,lines) in [(contract_types::Ty::Number,vec![2,3,7]),(contract_types::Ty::String,vec![])] {
        c.types.components[0].slots[0]=ty;
        let result=counts::count_plural(&c);
        assert_eq!(result.iter().map(|e|e.span.line).collect::<Vec<_>>(),lines);
    }
    // The same spelling as an implicit router must retain its own slot.
    c.types.components[0].slots[0]=contract_types::Ty::Number;
    c.types.shapes.route_slot=Some("quantity".into());
    c.types.shapes.route_components.insert(c.expanded.root.name.clone());
    c.expanded.root.view=vec![quantity(11)];
    assert_eq!(counts::count_plural(&c).len(),1);
    c.types.shapes.route_slot=Some("route".into());
    c.types.shapes.map.insert(contract_syntax::EXACT_RM_SHAPE.into(),vec![]);
    c.expanded.root.view=vec![quantity(12),display(name("route",13),13),
        display(name(contract_syntax::EXACT_RM_RESOURCE,14),14)];
    assert_eq!(counts::count_plural(&c).len(),1);
}
