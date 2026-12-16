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
    // D2: all arrows finish together, immediately before the sibling.
    // Exercise one, two and three simultaneous pops, shadowing, a
    // still-live enclosing binder, and free reads on either side.
    let arrow=|key:&str,body|Expr::Arrow{params:vec![key.into()],body:Box::new(body),span:at()};
    let zero=Expr::Number(0.0,at());
    let two=arrow("a",arrow("b",zero.clone()));
    let d2=Expr::List(vec![two.clone(),ident("a")],at());
    let triple=arrow("a",arrow("b",arrow("c",ident("c"))));
    for e in [
        Expr::List(vec![arrow("a",zero.clone()),ident("a")],at()),
        d2.clone(),
        Expr::List(vec![ident("a"),two.clone(),ident("b")],at()),
        Expr::List(vec![arrow("a",arrow("a",ident("a"))),ident("a")],at()),
        Expr::Call("f".into(),vec![triple,ident("a"),ident("c")],at()),
        arrow("a",d2),
        arrow("b",Expr::List(vec![two,ident("a"),ident("b")],at())),
    ]{
        crate::disabled_look::free_reads(&e,&mut vec![],&mut vec![]);
        for name in ["a","b","c","missing"]{
            crate::disabled_look::styled(&[a("disabled",e.clone()),a("color",ident(name))]);
            crate::disabled_look::styled(&[a("disabled",ident(name)),a("filter",e.clone())]);
        }
    }
    // A lambda ends precisely where the sibling free read begins.
    let lambda=Expr::Arrow{params:vec!["a".into()],body:Box::new(ident("a")),span:at()};
    let siblings=Expr::List(vec![lambda.clone(),ident("a")],at());
    let nested=Expr::Arrow{params:vec!["b".into()],body:Box::new(
        Expr::List(vec![lambda.clone(),ident("b"),ident("a"),ident("c")],at())),span:at()};
    for e in [lambda,siblings,nested] {
        for mut bound in [vec![],vec!["c".to_string()],vec!["a".to_string(),"b".to_string()]]{
            crate::disabled_look::free_reads(&e,&mut bound,&mut vec![]);
        }
        for name in ["a","b","c","d"] {
            crate::disabled_look::styled(&[a("disabled",e.clone()),a("color",ident(name))]);
            crate::disabled_look::styled(&[a("disabled",ident(name)),a("filter",e.clone())]);
        }
    }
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
    for t in ["TeXt","email","url","tel","PASSWORD","number","date","Time","datetime-local","month","week","cHeCkBox","text ","","ÅBC","ZIP","A@Z[","İ","DATETIME-LOCAL"]{
        nodes.push(el("input",vec![a("type",text("old")),a("type",text(t))],vec![]));
    }
    let mut positional=el("input",vec![a("type",text("Checkbox"))],vec![]);
    if let Node::Element{positional:p,..}=&mut positional{p.push(ident("switch"))}
    nodes.push(positional);
    nodes.push(el("input",vec![a("type",text("checkbox")),a("role",text("switch"))],vec![]));
    nodes.push(el("input",vec![a("type",text("checkbox")),a("role",text("Switch"))],vec![]));
    for role in ["switchy","switch ","switc","switch\0",""]{
        nodes.push(el("input",vec![a("type",text("checkbox")),a("role",text(role))],vec![]));
    }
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
    value::grows(&branch(vec![],vec![]));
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
    covers_viewport(&[]);covers_viewport(&[branch(vec![],vec![])]);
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
#[test]
fn shadow_cases(){
    use exact_motion::Property;
    let shade=std::collections::BTreeMap::from([("shade".into(),vec![Property::BoxShadow])]);
    for n in [2,63,64,65,691,692,693,694,695,696,1200]{
        let stops=vec!["0";n].join(",");
        for card in [false,true]{
            shadow::transition(&a("transition",text(&format!("box-shadow 1s linear({stops})"))),card);
        }
        let row=a("animation",text(&format!("shade 1s linear({stops})")));
        let _=shadow::check_animations(&[row],&shade);
    }
    let mut attrs=vec![];
    for name in ["box-shadow","box-shadow-color",":hover box-shadow",":focus-visible box-shadow",":checked box-shadow",":disabled box-shadow",":active box-shadow",":focus box-shadow","checked","aria-checked","aria-selected","aria-pressed","disabled","class","color","transition"]{
        let row=a(name,text("all 2s"));
        shadow::is_shadow(&row);shadow::moves_to_card(&row);
        for card in [false,true]{shadow::keeps(&row,card);}
        attrs.push(row);
    }
    for card in [false,true]{
        let mark=shadow::mark(card,at());
        shadow::part(&[mark.clone()]);
        shadow::part(&[a(&mark.name[3..],text(""))]);
        shadow::part(&[a("skip",text("")),mark,shadow::mark(!card,at())]);
        shadow::class_rows(&mut attrs.clone(),card);
        for s in ["","none","bad 3qq","all 2s","opacity 20ms, box-shadow 1s ease","1s, color 2s","ALL 1s steps(3, end)","box-shadow-color 3s","box-shadow 3s, opacity 1s, all 1s linear(0, 1)","all 1s, box-shadow 1s, box-shadow 2s"]{
            let t=Expr::Ternary(Box::new(ident("on")),Box::new(text(s)),Box::new(ident("fallback")),at());
            for e in [text(s),t.clone(),Expr::Let{name:"p".into(),value:Box::new(text("all 1s")),body:Box::new(t),span:at()}]{
                shadow::transition(&a("transition",e),card);
            }
        }
    }
    for i in 0..=attrs.len(){shadow::card(&attrs,&attrs[..i]);}
    let frames=std::collections::BTreeMap::from([("pop".into(),vec![Property::Opacity,Property::BoxShadow]),("fade".into(),vec![Property::Opacity])]);
    for key in ["animation","animation-name","-exact-exit-animation"]{
        for e in [text("pop"),text("pop 1s ease"),text("fade 1s, pop 2s"),text("fade"),text("fade, pop "),ident("dynamic"),Expr::None(at()),text("?? 21z"),
                  Expr::Ternary(Box::new(ident("on")),Box::new(text("fade")),Box::new(Expr::None(at())),at())]{
            let mut row=a(key,e);row.span=Span::at(3,4,5,0);
            for list in [vec![row.clone()],vec![a("animation",text("pop 1s")),row]]{
                let _=shadow::check_animations(&list,&frames);
                let _=shadow::check_animations(&list,&Default::default());
            }
        }
    }
}
#[test]
fn column_cases(){
    let line=leaf("text");
    let mut nodes=vec![line.clone(),branch(vec![leaf("row")],vec![branch(vec![leaf("row")],vec![leaf("text")])])];
    let col=el("column",vec![],nodes.clone());nodes.push(col.clone());
    for node in &nodes{
        let _=over(node,&mut |n|Ok(n.clone()));
        let _=over(node,&mut |_|crate::err("stop","stop",at()));
    }
    let conditional=|name:&str,line|Expr::Ternary(Box::new(ident(name)),Box::new(text("auto")),Box::new(Expr::None(at())),Span::at(line,4,5,0));
    let own=el("column",vec![a("min-height",conditional("x",4))],vec![line.clone()]);
    cell::column(&own,&[a("height",conditional("y",5))],ClassRows{rows:&|_|Ok(None),without_inherited:&|_|None,cx:None});
    let mut seed=0x5a7eu32;
    for key in ["height","align-items","min-height","background-color","border-radius","border-top-left-radius","padding","font","justify-content"]{
        let choices=[text("auto"),Expr::None(at()),ident("mode"),Expr::Bool(true,at()),Expr::Bool(false,at())];
        for _ in 0..13{
            let mut pick=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);Box::new(choices[seed as usize%choices.len()].clone())};
            let val=Expr::Ternary(pick(),pick(),pick(),at());
            let row=a(key,val);
            let classed=|_:&[Attr]|Ok(Some(("sample".into(),vec![row.clone()])));
            for class in [ClassRows{rows:&|_|Ok(None),without_inherited:&|_|None,cx:None},ClassRows{rows:&classed,without_inherited:&|_|None,cx:None}]{
                for n in [col.clone(),el("column",vec![row.clone()],vec![line.clone()]),leaf("column"),branch(vec![],vec![])]{
                    cell::column(&n,std::slice::from_ref(&row),class);
                }
            }
        }
    }
}
#[test]
fn list_cases(){
    for key in ["padding","padding-inline","padding-block","padding-left","padding-right","color","box-sizing","display"]{
        for width in ["width","min-width","max-width","color"]{
            let attrs=vec![a(key,text("auto")),a(width,text("100%"))];
            for i in 0..=attrs.len(){
                side_rows(&attrs[..i],&attrs[i..],at());
                for style in STYLES{
                    for cover in [true,false]{list_rows(style,at(),cover,&attrs[..i]);}
                }
            }
        }
    }
}
#[test]
fn sides_plan_cases(){
    use crate::group_bridge::*;
    let class=vec![a("padding",text("1 2 3 4")),a("padding-inline",text("1 2")),a("padding-block",ident("p")),a("width",text("auto"))];
    for i in 0..=class.len(){
        let attrs=&class[..i];let mut w=Wire::default();let p=w.start(0,"");w.attrs(attrs);w.attrs(&class);w.end(p);
        let output=class_plan(attrs,&class,at());capture(77,&w,u32::try_from(output.len()).unwrap(),&output);
    }
}
