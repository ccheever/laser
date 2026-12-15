use super::*;
fn at()->Span{Span::at(1,2,3,0)}
fn text(s:&str)->Expr{Expr::Str(s.into(),at())}
fn ident(s:&str)->Expr{Expr::Ident(s.into(),at())}
fn a(name:&str,value:Expr)->Attr{Attr{name:name.into(),value,written:true,span:at()}}
fn el(tag:&str,attrs:Vec<Attr>,children:Vec<Node>)->Node{
    Node::Element{tag:tag.into(),attrs,children,span:at(),instance:0,positional:vec![]}
}
fn leaf(tag:&str)->Node{el(tag,vec![],vec![])}
fn branch(yes:Vec<Node>,no:Vec<Node>)->Node{
    Node::When{tag:5,cond:ident("on"),then:yes,otherwise:no,span:at()}
}
#[test]
fn cell_cases(){
    let typed=Expr::Typed(Box::new(text("block")),contract_syntax::TypeExpr::Named("string".into(),at()),at());
    for attrs in [vec![],vec![a("display",typed)],vec![a("listStyle",ident("x"))],
        vec![a("display",text("grid"))],vec![a("estimated-item-width",text("42"))],
        vec![a("display",ident("x"))],vec![a("display",text("flex"))],
        vec![a("display",text("flex")),a("flex-direction",text("column"))],
        vec![a("display",text("grid")),a("display",text("block"))]]{
        for tag in ["list","row"]{for grouped in [true,false]{
            crate::cells::rows(tag,&attrs,&[],grouped);
        }}
    }
    for x in ["auto","scroll","hidden"]{for y in ["clip","hidden","scroll"]{
        crate::cells::rows("list",&[a("overflow-x",text(x)),a("overflow-y",text(y))],&[],false);
    }}
    let section=leaf("section");
    for n in [leaf("row"),section.clone(),el("view",vec![],vec![section.clone()]),
        branch(vec![],vec![branch(vec![section],vec![])])]{
        crate::cells::sectioned(&[n.clone()]);
        crate::cells::rows("list",&[],&[n],false);
    }
    let mut attrs=Vec::new();
    for key in ["","background","background-blend","padding","border","bordered","box-shadow","box-shadow-extra","box-shado","color","-exact-row-look","padding-top","color"]{
        let attr=a(key,ident("q"));
        crate::row_look::look(&attr);
        attrs.push(attr);
        crate::row_look::yielded(&el("row",attrs.clone(),vec![]));
    }
    crate::row_look::yielded(&branch(vec![],vec![]));
    crate::row_look::yielded(&el("row",vec![a("-exact-row-look",text("platform"))],vec![]));
}
#[test]
fn disabled_cases(){
    let arrow=Expr::Arrow{params:vec!["x".into()],body:Box::new(Expr::List(vec![ident("x"),ident("y"),ident("y")],at())),span:at()};
    let bind=Expr::Let{name:"x".into(),value:Box::new(ident("x")),body:Box::new(arrow.clone()),span:at()};
    for value in [arrow,bind,ident("x"),ident("y"),Expr::Bool(false,at()),Expr::Call("x".into(),vec![ident("z")],at())]{
        crate::disabled_look::free_reads(&value,&mut vec![],&mut vec![]);
        for key in ["opacity","color","filter","width","border-top"]{
            crate::disabled_look::styled(&[a("disabled",ident("x")),a(key,value.clone())]);
            crate::disabled_look::styled(&[a("disabled",ident("y")),a("disabled",value.clone()),a(key,ident("x"))]);
        }
    }
    for key in ["background","background-color","background-image","border","border-top","border-right","border-bottom","border-left","border-color","border-top-color","border-right-color","border-bottom-color","border-left-color","border-radius","border-left-colorX"]{
        crate::disabled_look::styled(&[a(key,ident("x")),a("disabled",ident("x"))]);
    }
}
#[test]
fn inputs_cases(){
    for tag in ["row","column"]{
        for attrs in [vec![],vec![a("flex-direction",text("column-reverse"))],
            vec![a("flex-direction",text("column")),a("flex-direction",ident("x"))],
            vec![a("flex-direction",text("row"))]]{
            column_row(tag,&attrs);
        }
    }
    let hidden_node=el("row",vec![a("display",text("none"))],vec![]);
    let mut nodes=vec![leaf("input"),leaf("select"),leaf("row"),hidden_node.clone(),branch(vec![],vec![]),el("input",vec![a("type",ident("x"))],vec![])];
    for t in ["TeXt","email","url","tel","PASSWORD","number","date","Time","datetime-local","month","week","cHeCkBox","text ","","ÅBC"]{
        nodes.push(el("input",vec![a("type",text("old")),a("type",text(t))],vec![]));
    }
    let mut positional=el("input",vec![a("type",text("Checkbox"))],vec![]);
    if let Node::Element{positional:p,..}=&mut positional{p.push(ident("switch"))}
    nodes.push(positional);
    nodes.push(el("input",vec![a("type",text("checkbox")),a("role",text("switch"))],vec![]));
    nodes.push(el("input",vec![a("type",text("checkbox")),a("role",text("Switch"))],vec![]));
    for n in nodes {
        inputs::input_type(&n); hidden(&n); switch(&n); text_field(&n); field_kind(&n);
        field_beside_label(&[n.clone()]);
        field_beside_label(&[hidden_node.clone(),leaf("text"),leaf("row"),n,leaf("select")]);
    }
}
fn icon(s:&str)->Node{
    let mut n=leaf("image");
    if let Node::Element{positional,..}=&mut n{positional.push(text(&format!("symbol:{s}")))}
    n
}
#[test]
fn title_and_action_cases(){
    let face=el("button",vec![],vec![leaf("text")]);
    let hidden=el("text",vec![a("display",text("none"))],vec![]);
    let chevron=icon("sf/chevron.right");
    let star=icon("sf/star");
    let value=leaf("text");
    for mut parts in [vec![],vec![face.clone()],vec![hidden.clone(),face.clone()],
        vec![star.clone(),face.clone()],vec![leaf("input"),face.clone()],
        vec![value.clone(),face.clone()],vec![leaf("row"),face.clone()],
        vec![branch(vec![star.clone()],vec![]),face.clone()],
        vec![el("link",vec![],vec![branch(vec![value.clone()],vec![]),star.clone()])],
        vec![el("button",vec![a("buttonStyle",text("filled"))],vec![value.clone()])],
        vec![el("button",vec![a("appearance",text("auto"))],vec![value.clone()])],
        vec![el("button",vec![a("flex-direction",text("column"))],vec![value.clone()])],
        vec![el("button",vec![],vec![leaf("row"),value.clone()])],
        vec![el("link",vec![],vec![hidden.clone()])],
        vec![el("link",vec![],vec![star.clone()])]]{
        title_button(None,&parts);
        parts.push(branch(vec![],vec![value.clone()]));
        title_button(None,&parts);
    }
    title_face(&face);
    title_face(&branch(vec![],vec![]));
    for mut nodes in [vec![],vec![value.clone()],vec![star.clone()],vec![chevron.clone()],
        vec![star.clone(),hidden.clone()],vec![icon("checkmark")],
        vec![branch(vec![star.clone()],vec![])],vec![branch(vec![chevron.clone()],vec![])],
        vec![branch(vec![],vec![])],vec![branch(vec![star.clone(),star.clone()],vec![])],
        vec![branch(vec![],vec![branch(vec![],vec![chevron.clone()])])],
        vec![branch(vec![chevron.clone()],vec![branch(vec![],vec![])])],
        vec![branch(vec![star.clone()],vec![chevron.clone()])]]{
        let link=el("link",vec![],nodes.clone());
        disclosure(None,&link);
        nodes.push(hidden.clone());
        disclosure(None,&el("link",vec![],nodes.clone()));
        nodes.push(value.clone());
        action_cell(None,&nodes);
    }
    action_cell(None,&[]);
    let mut ink=chevron;
    if let Node::Element{attrs,..}=&mut ink {attrs.push(a("ua:color",text("orange")))}
    disclosure(None,&ink);
    for b in [true,false]{for c in [true,false]{
        let mark=actions::mark(b,c,at());
        actions::said(mark.as_slice());
    }}
    actions::said(&[a(actions::ACTION_MARK,ident("x")),a(actions::ACTION_MARK,Expr::Bool(true,at()))]);
}
#[test]
fn native_cases(){
    for s in ["margin","margin-block","margin-left","margin-right","margin-inline","margin-inline-start","margin-inline-end","margin-top"]{
        margins_said(&[a(s,ident("x"))]);
    }
    let value=Expr::Ternary(Box::new(ident("b")),Box::new(text("-exact-grouped-button-padding-start")),Box::new(text("anything")),at());
    for margins in [true,false]{
        native_row(at(),margins);
        for mut v in [vec![],vec![a("color",text("x"))],vec![a("margin-left",ident("v"))],
            vec![a("margin-left",text("q")),a("padding-left",value.clone())]]{
            native_rows(&mut v,margins);
        }
    }
}
#[test]
fn shapes(){
    let t=leaf("text");
    let h=el("text",vec![a("display",text("none"))],vec![]);
    let pair=branch(vec![t.clone()],vec![t.clone(),t.clone()]);
    let optional=branch(vec![],vec![t.clone()]);
    let mut many=vec![vec![],vec![t.clone()],vec![pair.clone()],vec![optional.clone()],
        vec![pair.clone(),optional.clone()],vec![t.clone(),h.clone(),optional.clone()],
        vec![leaf("row")],vec![branch(vec![],vec![leaf("button")])],
        vec![branch(vec![optional.clone()],vec![pair.clone()])],
        vec![t.clone(),leaf("input")],vec![t.clone(),el("input",vec![a("type",text("CHECKBOX"))],vec![])],
        vec![icon("sf/star"),t.clone(),icon("checkmark")],
        vec![branch(vec![],vec![icon("sf/star")]),t.clone(),branch(vec![],vec![icon("checkmark")])],
        vec![t.clone(),el("button",vec![],vec![icon("sf/info.circle")])]];
    for v in many.clone(){
        let col=el("column",vec![],v);
        one_line(&col);stacks(&col);
        many.push(vec![icon("sf/star"),col,icon("sf/chevron.forward")]);
    }
    for v in many{cell_lines(&v);cell::text_lines(&v);text_stack(None,&v);standard(None,&v);}
    for n in [leaf("header"),leaf("footer"),branch(vec![],vec![leaf("footer")]),
        leaf("row"),el("view",vec![],vec![leaf("footer")]),
        branch(vec![Node::Let{name:"x".into(),value:ident("x"),body:vec![leaf("header")],span:at()}],vec![])]{
        stray_label(&n);
    }
}
#[test]
fn value_cases(){
    for name in ["flex","flex-grow","flex-shrink","flex-basis","min-width","width","height"]{
        for e in [ident("x"),text(" none "),text("0.5"),text(""),text("　none"),text("noneX"),text("1"),Expr::Number(-2.0,at()),Expr::Number(0.0,at()),Expr::Number(0.1,at())]{
            let n=el("column",vec![a(name,e)],vec![]);
            sized(&n);grows(&n);
        }
    }
    let t=leaf("text");
    let button=el("button",vec![],vec![t.clone()]);
    for title in ["text","column","row"]{
        for rest in [vec![],vec![t.clone()],vec![t.clone(),t.clone()],vec![button.clone()],
            vec![leaf("button")],vec![branch(vec![t.clone()],vec![])],vec![t.clone(),leaf("input")]]{
            for (swiped,lines) in [(false,true),(true,false),(false,false),(true,true)]{
                let mut nodes=vec![el(title,vec![a("color",text("red")),a("flex",text("1"))],vec![])];
                nodes.extend(rest.clone());
                let counts:Vec<_>=(0..nodes.len()).map(|i|(Count::Known(i),Count::Known(i+1))).collect();
                value::boxed(&nodes,nodes.clone(),&counts,swiped,lines,ident("grow"),at());
            }
        }
    }
    let nodes=vec![leaf("input"),el("column",vec![a("margin-top",text("3")),a("flex-shrink",text("1"))],vec![]),t];
    for count in [Count::Known(1),Count::Cond(ident("x"),0,1)]{
        let c=[(Count::Known(0),Count::Known(0)),(Count::Known(0),count),(Count::Known(1),Count::Known(2))];
        value::boxed(&nodes,nodes.clone(),&c,false,true,ident("grow"),at());
    }
}
#[test]
fn groups_cases(){
    for tag in ["list","column"]{
        for style_name in ["none","inset-grouped","plain","grouped","invalid"]{
            for suffix in [None,Some(a("appearance",text("none"))),Some(a("appearance",ident("x"))),Some(a("virtualized",Expr::Bool(false,at()))),Some(a("virtualized",ident("x")))]{
                let mut attrs=vec![a("listStyle",text(style_name))];
                if let Some(mut t)=suffix{t.span=Span::at(2,1,2,0);attrs.push(t)}
                let _=style(tag,&attrs);
                let _=grouped_choice(&attrs,&[],&[]);
                let _=grouped_choice(&[],&attrs,&[]);
            }
        }
    }
    let _=style("list",&[a("listStyle",ident("n"))]);
    for one in STYLES{for two in ["plain","grouped","inset-grouped","x"]{
        let mut second=a("listStyle",text(two));second.span=Span::at(4,2,4,0);
        let _=grouped_choice(&[],&[a("listStyle",text(one))],&[second]);
    }}
    let mut rows=vec![a("viewport-fit",text("cover"))];
    for key in ["padding","ua:button-context","ua:grouped-action","ua:grouped-row-separator","ua:color","ua:","ua:button-context","ua"]{
        rows.push(a(key,text("blue")));
        row_separator(&rows);button_context(&rows);split(&rows);
        let n=el("view",rows.clone(),vec![]);
        covers_viewport(&[n.clone()]);
        unsheet(&[branch(vec![n],vec![])]);
    }
}
#[test]
fn line_cases(){
    let t=leaf("text");
    let h=el("text",vec![a("display",text("none"))],vec![]);
    let pair=branch(vec![t.clone()],vec![]);
    let both=branch(vec![t.clone()],vec![t.clone()]);
    for own in ["color","font-size","font","class","style","className","other"]{
        for c in [vec![t.clone(),t.clone()],vec![pair.clone(),t.clone(),t.clone()],
            vec![h.clone(),leaf("row"),t.clone()],vec![both.clone(),t.clone()],
            vec![branch(vec![pair.clone()],vec![h.clone()]),t.clone()]]{
            let attrs=vec![a(own,ident("x"))];
            let node=el("column",attrs.clone(),c.clone());
            stack_lines(&c,&attrs);
            stack_of_lines(&node,attrs);
            lines::subtitle(&node,Expr::None(at()));
            lines::subtitle(&node,ident("pad"));
        }
    }
    lines::subtitle(&pair,text("yes"));
    stack_of_lines(&pair,vec![]);
}
#[test]
fn messages_cases(){
    let word=|s:&str,attrs:Vec<Attr>|{
        let mut t=el("text",attrs,vec![]);
        if let Node::Element{positional,..}=&mut t{positional.push(text(s))}
        t
    };
    let yes=word("yes",vec![]);
    let no=word("no",vec![]);
    let simple=branch(vec![yes.clone()],vec![no.clone()]);
    let mut on=branch(vec![yes.clone()],vec![]);
    if let Node::When{cond,..}=&mut on{*cond=Expr::Bool(true,at())}
    let m=Node::Match{tag:7,subject:ident("pick"),some:("n".into(),vec![yes.clone()]),none:vec![no.clone()],span:at()};
    let mut chains=vec![vec![on],vec![simple.clone()],vec![m],vec![],vec![yes.clone()],vec![leaf("row")],
        vec![branch(vec![simple.clone()],vec![yes.clone()])],vec![branch(vec![yes.clone()],vec![])],
        vec![yes.clone(),no.clone()],vec![branch(vec![leaf("text")],vec![no.clone()])],
        vec![branch(vec![leaf("row")],vec![yes.clone()])]];
    for value in [text("red"),text("blue"),ident("x"),Expr::Number(1.0,at()),Expr::Bool(true,at())]{
        for other in [text("red"),value.clone()]{
            chains.push(vec![branch(vec![word("a",vec![a("color",value.clone())])],vec![word("b",vec![a("color",other)])])]);
        }
    }
    for tag in ["header","footer","row"]{
        for c in &chains {
            messages::label(tag,c);messages::text_label(c);
            for owners in [vec![],vec![(5,0)],vec![(5,1)],vec![(7,1)],vec![(5,2)]]{
                let set=owners.into_iter().collect();
                let label=el(tag,vec![],c.clone());
                messages::fold_label(&label,&set);folds(&label,&set);
            }
        }
        for flow in [None,Some("if"),Some("for"),Some("match"),Some("let"),Some("with style")]{
            messages::stray_message(&Stray{tag:tag.into(),span:at(),flow});
        }
    }
}
