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
}
