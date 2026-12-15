use crate::group_bridge::observed;
#[test]
fn row_edits(){
    let class=ClassRows{rows:&|_|Ok(None),without_inherited:&|_|None,cx:None};
    let text_node=leaf("text");
    let label=el("column",vec![],vec![text_node.clone(),leaf("text")]);
    let both=branch(vec![leaf("text")],vec![]);
    let samples=vec![
        vec![],vec![text_node.clone()],vec![text_node.clone(),leaf("text")],
        vec![icon("info.circle"),leaf("text"),icon("chevron.right")],
        vec![leaf("text"),icon("checkmark")],
        vec![leaf("row")],vec![leaf("view")],vec![label.clone()],
        vec![label.clone(),leaf("text")],
        vec![el("column",vec![],vec![leaf("text")]),leaf("text")],
        vec![both.clone(),leaf("text"),leaf("text")],
        vec![branch(vec![both.clone()],vec![leaf("text")]),leaf("text")],
        vec![el("text",vec![a("display",text("none"))],vec![]),leaf("text")],
        vec![leaf("text"),el("input",vec![a("type",text("checkbox")),a("role",text("switch"))],vec![])],
        vec![leaf("text"),el("input",vec![a("type",text("text")),a("flex",text(" 2.5 "))],vec![])],
        vec![leaf("text"),el("select",vec![a("flex",Expr::Number(2.,at()))],vec![])],
        vec![leaf("text"),el("button",vec![],vec![icon("info.circle")])],
        vec![el("button",vec![],vec![leaf("text")]),leaf("text")],
    ];
    for tag in ["row","button","column"]{
        for attrs in [vec![],vec![a("appearance",text("auto"))],vec![a("aria-selected",ident("flag"))],
            vec![a("destructive",Expr::Bool(true,at()))],vec![a("padding-top",text("2px")),a("disabled",ident("d")),a("destructive",ident("x"))]]{
            for (i,children) in samples.iter().enumerate(){
                let n=el(tag,attrs.clone(),children.clone());
                let result=row(&n,i%2==0,i%3==0,class);
                observed(&format!("row-{tag}-{i}"),&result);
            }
        }
    }
    let _=value::grows(&both);
}
#[test]
fn section_edits(){
    let h=el("header",vec![],vec![leaf("text")]);
    let f=el("footer",vec![],vec![leaf("text")]);
    let r=el("row",vec![],vec![leaf("text"),icon("chevron.forward")]);
    let children=vec![vec![],vec![r.clone()],vec![h.clone(),r.clone(),f.clone()],vec![r.clone(),h.clone()],vec![h.clone(),h.clone()],vec![f.clone(),f],vec![branch(vec![],vec![h])],vec![leaf("header")],vec![leaf("footer")],vec![branch(vec![r],vec![])]];
    let classes=|attrs:&[Attr]|Ok(attrs.iter().any(|a|a.name=="class").then(||("shadow".into(),vec![a(":disabled box-shadow",text("none"))])));
    let class=ClassRows{rows:&classes,without_inherited:&|_|None,cx:None};
    let arms=HashSet::new();
    for style in STYLES{
        for attrs in [vec![],vec![a("background-color",text("transparent"))],vec![a("background-color",text("red"))],
            vec![a("class",text("foo")),a("transition",text("all 1s")),a("disabled",ident("off"))],
            vec![a("height",text("10px"))],vec![a("display",text("none"))],vec![a("display",text("grid"))],
            vec![a("box-shadow",text("none")),a("transition",text("all 1s"))],
            vec![a("background-color",text("transparent")),a("box-shadow",text("none"))],
            vec![a("background-color",text("transparent")),a("class",text("foo"))]]{
            for (i,cs) in children.iter().enumerate(){
                let n=el("section",attrs.clone(),cs.clone());
                let arg=if i%2==0{vec![n]}else{vec![branch(vec![n.clone()],vec![]),n]};
                observed(&format!("section-{style}-{i}"),&sections(style,&arg,class,&arms));
            }
        }
        observed("section-bad",&sections(style,&[leaf("view")],class,&arms));
    }
}

#[test]
fn symbol_edits(){
    for s in ["checkmark","chevron.right","chevron.forward","unknown",""]{
        observed("accessory",&accessory(s));
    }
    for s in ["", "sf/", "sf/chevron.right", "sf/chevron.forward", "sf/info.circle", "sf/star", "info.circle", "info", "forward-chevron","arrow_forward_ios", "checkmark", "unknown", "plus"]{
        observed("symbol",&symbol(None,&icon(s)));
    }
    for elem in [leaf("image"),leaf("link"),leaf("text"),branch(vec![],vec![])]{observed("symbol",&symbol(None,&elem));}
    let mut n=leaf("image");
    if let Node::Element{positional,..}=&mut n{
        positional.push(Expr::Template(vec![TemplatePart::Text("symbol:".into()),TemplatePart::Expr(ident("icon"))],at()));
    }
    observed("template",&symbol(None,&n));
}
#[test]
fn class_edits(){
    for key in ["padding","padding-block","padding-inline","width"]{
        for e in [text("1px 2px"),text("1 2 3 4 5"),expr_choice(),ident("value"),Expr::Number(1.,at())]{
            let class=[a(key,e),a("color",text("red"))];
            for own in [&[][..],&class[..1],&class[..]]{
                observed("sides",&inspect_class(own,&class));
            }
        }
    }
}
fn expr_choice()->Expr{
    Expr::Ternary(Box::new(ident("ok")),Box::new(text("1px 2px")),Box::new(text("2px")),at())
}
