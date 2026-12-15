#[test]
fn trees(){
    use exact_plan::builder::PlanBuilder;
    use contract_types::Scope;
    use std::collections::BTreeMap;
    let file=contract_syntax::parse("component App\n  view\n    text \"A\"\n").unwrap();
    let checked=contract_types::check(&file,crate::tags::style).unwrap();
    // CONSTRUCT
    let scope=Scope::default();
    for word in ["switch","multiple","other"]{for kind in [None,Some("file"),Some("checkbox")]{
        let mut b=vec![]; let _=l.control_word("input",&Expr::Ident(word.into(),sp(51)),kind,&[],&mut b);
        let e=l.b.constant(&exact_plan::Value::Bool(true));
        b.push(crate::prop_row(exact_kernel_style::PropId::Checked,e,true));
        let _=controls::derived_rows(&mut b);
    }}
    let words=elem("text",vec![],vec![],1);
    let cancel=elem("button",vec![a("commandfor","id",3),a("command","close",4)],vec![],2);
    let action=elem("button",vec![a("commandfor","id",6),a("command","close",7),a("press","x",8)],vec![],5);
    let field=elem("input",vec![],vec![],9);
    let bad=elem("column",vec![],vec![],11);
    let absent=elem("button",vec![],vec![],12);
    let invalid=elem("button",vec![a("press","x",14)],vec![],13);
    let alt=|a:Node,b:Node|Node::When{tag:0,cond:Expr::Bool(true,sp(15)),then:vec![a],otherwise:vec![b],span:sp(16)};
    let each=|x:Node|Node::Each{tag:0,var:"x".into(),index:None,list:Expr::None(sp(17)),key:Expr::None(sp(18)),body:vec![x],span:sp(19)};
    let other=elem("input",vec![],vec![],20);
    let back=elem("button",vec![a("commandfor","id",22),a("command","close",23)],vec![],21);
    for nodes in [vec![],vec![words.clone()],vec![words.clone(),cancel.clone()],vec![words.clone(),action.clone(),cancel.clone()],
        vec![words.clone(),words.clone(),field.clone(),cancel.clone(),action.clone()],
        vec![field.clone()],vec![words.clone(),field.clone(),other.clone()],vec![words.clone(),each(field.clone())],
        vec![words.clone(),alt(field.clone(),other.clone()),action.clone(),cancel.clone()],
        vec![words.clone(),alt(cancel.clone(),back.clone())],vec![words.clone(),each(cancel.clone())],
        vec![words.clone(),bad],vec![absent],vec![invalid],vec![cancel.clone(),back],
        vec![words.clone(),cancel.clone(),action.clone(),action.clone(),action.clone()],
        vec![words.clone(),action.clone(),field.clone()],vec![words.clone(),each(action.clone()),cancel.clone()]]{
        let mut attrs=vec![a("role","alertdialog",31),a("id","id",32)];
        for c in ["any","none","foo","closerequest"]{
            let _=l.check_menu_shapes("dialog",&attrs,&nodes,sp(30));
            attrs.push(a("closedby",c,33));
        }
        let _=l.check_menu_shapes("hr",&[],&nodes,sp(30));
        for label in ["aria-label","display","x"]{
            let _=l.alert_parts("dialog",&[a(label,"hello",42)],&nodes,true,sp(41),0);
        }
    }
    for level in ["1","2","3","4","5","-1","1.5","bad","?","NaN","inf"," 1 ","a?b"]{
        let mut attrs=vec![a("role","heading",52),a("aria-level",level,53)];
        for value in [Expr::None(sp(55)),Expr::Str("x".into(),sp(56))]{
           let _=l.heading_style("text",&attrs,&scope,0,&mut vec![]);
           let mut font=a("font","x",54);font.value=value;attrs.push(font);
        }
        let _=l.heading_style("text",&attrs,&scope,0,&mut vec![]);
    }
    let _=l.heading_style("text",&[a("role","heading",52)],&scope,0,&mut vec![]);
    let label=elem("text",vec![],vec![],101);
    let mut image=elem("image",vec![],vec![],102);
    for source in ["symbol:add","symbol:sf/a","symbol:sf/","symbol:bad","a.png","symbol:icon|foo","symbol:arrow_back_ios"]{
        if let Node::Element{positional,..}=&mut image{positional[0]=Expr::Str(source.into(),sp(103));}
        for name in ["classX","width","role","color","-exact-tint-color","font-weight","testId"]{
            let mut n=image.clone();if let Node::Element{attrs,..}=&mut n{*attrs=vec![a(name,"x",104)]}
            let _=l.check_native_button(&[],&[n],sp(100));
        }
        let _=l.check_native_button(&[a("aria-label","x",105)],&[image.clone()],sp(100));
        let _=l.check_native_button(&[],&[image.clone()],sp(100));
    }
    for (name,v) in [("href","x"),("type","submit"),("type","button"),("role","x"),("role","button"),("glassGroup","x"),("display","block"),("align-items","left"),("flex-direction","x"),("buttonStyle","?"),("buttonStyle","bad"),("buttonStyle","filled"),("background","red"),("toggle","?"),("change","?"),("transition","?"),("transition","height 1s"),("animation","bad 1s"),("animation","?"),("font-size","20"),("commandfor","foo"),("padding","2")]{
        let _=l.check_native_button(&[a(name,v,200)],std::slice::from_ref(&label),sp(100));
    }
    let badge=elem("box",vec![],vec![label.clone()],106);
    for nodes in [vec![],vec![badge.clone()],vec![badge.clone(),badge.clone()],vec![badge.clone(),label.clone()],vec![alt(label.clone(),image.clone())],vec![each(label.clone())],vec![label.clone();3],vec![image.clone();2],vec![label.clone(),image.clone()],vec![elem("text",vec![a("width","x",107)],vec![],108)],vec![elem("text",vec![],vec![label.clone()],109)]]{
        for attrs in [vec![],vec![a("role","tab",110),a("aria-controls","x",111)]]{
            let _=l.check_native_button(&attrs,&nodes,sp(100));
        }
    }
    for pos in [vec![],vec![Expr::None(sp(120))],vec![Expr::Str(" ".into(),sp(121))]]{
        let mut n=label.clone();if let Node::Element{positional,..}=&mut n{*positional=pos;}
        let _=l.check_native_button(&[],&[n],sp(100));
    }
}
