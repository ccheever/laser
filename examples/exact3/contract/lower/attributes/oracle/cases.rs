use crate::*;
use contract_syntax::{Attr, Expr, Span};
fn lit(s: impl AsRef<[u8]>) -> String {
    let mut out = String::from("b\"");
    for &b in s.as_ref() {
        if (32..127).contains(&b) && !matches!(b, b'"' | b'\\') {
            out.push(b as char);
        } else {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out.push('"');
    out
}
fn answer(group: &str, test: String) {
    println!("\nATTR_VECTOR {group} {test}");
}
#[test]
fn wrappers() {
    let mut seed = 1153u32;
    for tag in [
        "view", "column", "row", "rows", "Row", "table", "dl", "", "列", "view\0",
    ] {
        for _ in 0..4 {
            let t = if seed % 2 == 0 {
                tag.to_string()
            } else {
                format!("{tag}{}", seed % 11)
            };
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            answer(
                "div",
                format!("cl_tables_is_div({})=={}", lit(&t), tables::is_div(&t)),
            );
        }
    }
}
use crate::attribute_projection::{fixed, Stream};
fn attrs(s: &str) -> Vec<Attr> {
    s.split('|')
        .filter(|v| !v.is_empty())
        .enumerate()
        .map(|(i, part)| {
            let (key, v) = part.split_once('=').unwrap();
            let span = Span::at(1 + u32::try_from(i).unwrap(), 2, 7, 3);
            let value = match v {
                "?" => Expr::Ident("dynamic".into(), span),
                "true" => Expr::Bool(true, span),
                "false" => Expr::Bool(false, span),
                _ if v.starts_with("~~") => Expr::Unary(
                    contract_syntax::UnOp::Neg,
                    Box::new(Expr::Unary(
                        contract_syntax::UnOp::Neg,
                        Box::new(Expr::Number(v[2..].parse().unwrap(), span)),
                        span,
                    )),
                    span,
                ),
                _ if v.starts_with('~') => Expr::Unary(
                    contract_syntax::UnOp::Neg,
                    Box::new(Expr::Number(v[1..].parse().unwrap(), span)),
                    span,
                ),
                _ if v.starts_with('#') => Expr::Number(v[1..].parse().unwrap(), span),
                _ => Expr::Str(v.into(), span),
            };
            Attr {
                name: key.into(),
                value,
                span,
                written: true,
            }
        })
        .collect()
}
fn diag(err: Option<LowerError>) -> String {
    lit(err
        .map(|e| format!("{}\0{}", e.id, e.message))
        .unwrap_or_default())
}
#[test]
fn scroll() {
    use exact_kernel_style::StyleId::{Display, FlexDirection};
    use scroll_bounds::*;
    let mut seed = 1017u32;
    let mut samples = vec![
        "",
        "display=grid",
        "display=inline-grid",
        "display=inline-flex",
        "display=flex|flex-direction=column-reverse",
        "display=flex|flex-direction=?",
        "display=?",
        "display= \u{2002}FlEx |flex-direction= COLUMN ",
        "display=grid|display=block",
        "height=auto",
        "height=?",
        "max-height=#0",
        "position=absolute|left=?|right=?",
        "position=absolute|inset-inline-start=?|inset-inline-end=?",
        "position=absolute|left=?|inset-inline-end=?",
        "position=fixed|inset=?",
        "position=relative|inset=?",
        "position=sticky|inset=?",
        "position=static|inset=?",
        "inset=?",
        "position=?|top=?|bottom=?",
        "position=absolute|inset-block-start=?|inset-block-end=?",
        "width=?|aspect-ratio=auto",
        "width= AUTO |aspect-ratio=#2",
        "width=?|aspect-ratio=?",
        "width=?|width=auto|aspect-ratio=?",
        "overflow-y=hidden|overflow-y=visible",
        "flex=#0",
        "flex=none",
        "flex=bogus",
        "flex=initial",
        "flex=0 0 0px",
        "flex=0 0 0%",
        "flex=#1",
        "flex=~1",
        "flex=?",
        "flex=none|flex-grow=#1",
        "flex-grow=#1|flex=none",
        "flex-shrink=#1|flex=none",
        "flex-shrink=#0|flex=#2",
        "flex-shrink=?",
        "flex-basis=auto",
        "flex-basis=content",
        "flex-basis=#0",
        "flex-basis=?",
        "flex-basis= 0% ",
        "flex-grow=~2",
        "flex-grow=?",
        "min-height=#0",
        "min-height=#1",
        "min-height=?",
        "min-height=~0",
        "display=flex|flex-direction=column|height=auto",
        "display=flex|flex-direction=column|min-height=#0",
    ];
    let mut random = Vec::new();
    for _ in 0..28 {
        let mut pick = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            samples[seed as usize % samples.len()]
        };
        random.push(format!("{}|{}", pick(), pick()));
    }
    samples.extend(random.iter().map(String::as_str));
    samples.extend([
        "position=absolute|top=?",
        "position=absolute|bottom=?",
        "position=absolute|top=?|bottom=?",
        "position=absolute|inset-block-start=?",
        "position=absolute|top=?|inset-block-end=?",
        "flex-grow=~~0.5|inset-block-start=?",
        "flex-grow=~~0|inset-block-start=?",
        "flex-grow=~~-0.5|inset-block-start=?",
        "flex-shrink=~~0",
        "min-height=~~0",
        "flex=~~0",
        "flex=~~1",
        "display=flex|flex-direction=row-reverse|height=2",
        "display=flex|flex-direction=column-reverse|height=2",
        "display=flexible|flex-direction=column|height=2",
        "display=block|flex-direction=column|height=2",
        "display=flex|flex-direction=row|height=2",
        "display=flex|flex-direction=column|height=2",
        "flex-grow=true",
        "flex-grow=false",
        "flex-grow=#0",
        "flex=true",
        "flex-shrink=true|min-height=#0",
        "flex=0.000000000000000000000000000000000000000000000000000000000000000000000000000001 0 0%",
        "flex-basis=0.0000000000000000000000000000000000000000000000000000000000000000000000000000000%",
        "display=                                                                       grid",
        "width=                                                                      AUTO|aspect-ratio=1",
        "flex-direction=column------------------------------------------------------------------|display=flex|height=3",
        "display=grid|display=flex|height=auto|x=?|x=?|y=?|z=?|y=?|height=20|flex-direction=column",
        "overflow-y=hidden|x=?|y=?|z=?|a=?|b=?|c=?|d=?|overflow-y=visible",
        "flex=none|flex-shrink=#1|x=?|x=?|x=?|x=?|x=?|x=?|flex=none",
    ]);
    for (i, s) in samples.into_iter().enumerate() {
        let a = attrs(s);
        let tag = ["column", "button", "scroll", "view", "row"][i % 5];
        let f: &[(_, _)] = if i % 3 == 0 {
            &[(Display, "flex"), (FlexDirection, "column")]
        } else {
            &[]
        };
        let data = lit(Stream::attrs(&a).data);
        let mut flags = stacks(tag, f, &a) as u32;
        for b in [false, true] {
            flags = flags * 2 + insets_bound(&a, b) as u32;
            flags = flags * 2 + bounded_column(tag, &a, b) as u32;
            for c in [false, true] {
                flags = flags * 2 + shrinking_scroll(&a, b, c) as u32;
            }
        }
        let span = Span::at(20, 1, 6, 9);
        let observe = |b, c| diag(check(&a, b, c, span).err());
        answer("scroll",format!("cl_attributes_scroll_case(tag:{},fixed:{},a:{data},flags:{flags},lo:{},hi:{},free:{})",lit(tag),lit(fixed(f)),observe(true,false),observe(true,true),observe(false,false)));
    }
    for (tag, f) in [
        ("canvas", vec![]),
        (
            "box",
            vec![
                (Display, "flex"),
                (FlexDirection, "column"),
                (FlexDirection, "row"),
            ],
        ),
        ("box", vec![(Display, "grid")]),
        ("box", vec![(Display,"grid"),(Display,"flex"),(FlexDirection,"column"),(Display,"flex"),(Display,"flex"),(Display,"flex"),(Display,"flex"),(Display,"flex"),(Display,"flex")]),
        (
            "box",
            vec![(Display, "flex"), (FlexDirection, "column-reverse")],
        ),
        ("box", vec![(Display, "FLEX")]),
        ("box", vec![(Display, "block"), (Display, "grid")]),
    ] {
        answer(
            "scroll",
            format!(
                "cl_scroll_bounds_stacks(tag:{},fixed:{},a:b\"\")=={}",
                lit(tag),
                lit(fixed(&f)),
                stacks(tag, &f, &[])
            ),
        );
    }
}
fn el(tag: &str, line: u32) -> Node {
    Node::Element {
        tag: tag.into(),
        positional: vec![],
        attrs: vec![],
        children: vec![],
        span: Span::at(line, 1, 2, 3),
        instance: 33,
    }
}
#[test]
fn content() {
    use crate::attribute_projection::children_stream;
    let names = [
        "table", "caption", "thead", "tbody", "tfoot", "tr", "th", "td", "dl", "dt", "dd", "view",
        "column", "row", "text", "",
    ];
    let span = Span::at(113, 1, 3, 7);
    for tag in names {
        let d = tables::tag(tag);
        assert!(d.node_type == exact_kernel_style::NodeType::View && d.positional.is_none());
        let index = names.iter().position(|t| *t == d.fixed_props[0].1).unwrap();
        use exact_kernel_style::StyleId::{FontWeight, TextAlign};
        let index = index
            + 256
                * match d.fixed_styles {
                    [] => 0,
                    [(TextAlign, "center")] => 1,
                    [(FontWeight, "700"), (TextAlign, "center")] => 2,
                    _ => panic!(),
                };
        answer("tag", format!("cl_tables_tag({})=={index}", lit(tag)));
    }
    for parent in [None, Some(""), Some("view"), Some("column")] {
        let error = tables::check("text", parent, true, &attrs("rowspan=#-1"), &[], span).unwrap_err();
        assert_eq!(error.span, span);
        answer("parent",format!(
            "cl_attributes_parent_case(parent:{},present:{},expected:{})",
            lit(parent.unwrap_or_default()), parent.is_some(),diag(Some(error))));
    }
    let one = |tag: &str, parent: &str, group: bool, s: &str, kids: &str| {
        let a = attrs(s);
        let children: Vec<_> = kids
            .split_whitespace()
            .enumerate()
            .map(|(i, k)| {
                if k == "?" {
                    Node::Empty(span)
                } else {
                    el(k, 55 + u32::try_from(i).unwrap())
                }
            })
            .collect();
        let err = tables::check(
            tag,
            (!parent.is_empty()).then_some(parent),
            group,
            &a,
            &children,
            span,
        )
        .err();
        let data = Stream::attrs(&a);
        let ch = children_stream(&children);
        let p = match &err {
            None => 0,
            Some(e) if e.span == span => u32::MAX,
            Some(e) if e.span.line >= 55 => {
                u32::try_from(data.data.len()).unwrap() + ch.offsets[e.span.line as usize - 55]
            }
            Some(e) => data.offsets[e.span.line as usize - 1],
        };
        answer("content",format!("cl_attributes_table_case(tag:{},parent:{},group:{group},a:{},ch:{},pos:{p},msg:{})",lit(tag),lit(parent),lit(data.data),lit(ch.data),diag(err)));
    };
    for t in names {
        for p in ["", "table", "thead", "tbody", "tfoot", "tr", "dl"] {
            one(t, p, false, "", "");
        }
    }
    for t in ["dd", "dt", "text"] {
        one(t, "view", true, "", "");
    }
    one("view", "", false, "", "dd");
    one("view", "dl", false, "", "dd");
    one("text", "", false, "", "dt");
    one("dl", "", false, "", "...................................................................................長 row");
    one("view", "", false, "x=?|x=?|x=?|x=?|x=?|x=?|x=?|x=?|scope=bad", "dt");
    for kids in [
        "dd",
        "dt",
        "dt dd",
        "view dd",
        "dt column",
        "? dt",
        "dd ?",
        "row column",
        "? dd dt ?",
        "? ? ? ? ? ? ? ? dt view",
        "dd ? ? ? ? ? ? ? ? dt",
        "row ? ? ? ? ? ? ? ? dd",
    ] {
        one("dl", "", false, "", kids);
        one("column", "dl", false, "", kids);
    }
    for (tag, parent) in [("th", "tr"), ("td", "tr"), ("view", "")] {
        for s in [
            "scope=col",
            "scope=row",
            "scope=x",
            "scope=true",
            "scope=false",
            "scope=#0",
            "scope=?",
            "colspan=#0",
            "colspan=#1",
            "colspan=#1000",
            "colspan=#1001",
            "colspan=#2.5",
            "colspan=2",
            "rowspan=#-1",
            "rowspan=#0",
            "rowspan=#65534",
            "rowspan=#65535",
            "scope=invalid|colspan=#0",
            "colspan=#0|scope=invalid",
            "colspan=#-0",
            "rowspan=#-0",
            "colspan=#NaN",
            "rowspan=#NaN",
            "colspan=#inf",
            "rowspan=#inf",
            "colspan=#-inf",
            "rowspan=#-inf",
            "colspan=#5e-324",
            "rowspan=#5e-324",
            "rowspan=?",
            "colspan=~2",
            "foo=x|rowspan=false",
        ] {
            one(tag, parent, false, s, "")
        }
    }
}
#[test]
fn bodies() {
    let span = Span::at(42, 1, 2, 3);
    let branch = |then, otherwise| Node::When {
        tag: 1,
        cond: Expr::Bool(true, span),
        then,
        otherwise,
        span,
    };
    let row = || el("tr", 1);
    let other = || el("caption", 2);
    for children in [
        vec![],
        vec![other()],
        vec![row()],
        vec![row(), row(), other(), row()],
        vec![branch(vec![row()], vec![]), row()],
        vec![branch(vec![row(), row()], vec![other(), row()])],
        vec![branch(
            vec![branch(vec![row()], vec![other()])],
            vec![row()],
        )],
        vec![Node::Empty(span), row(), Node::Empty(span)],
        vec![branch(vec![row()], vec![row(), el("view", 3)])],
        vec![branch(vec![el("view", 3), row()], vec![]), row()],
        vec![branch(vec![row(), row()], vec![row(), row()])],
        vec![branch(vec![row(),row(),row(),row()],vec![row(),row(),other(),row()]),row()],
        vec![row(),row(),row(),row(),row(),row(),row(),row(),row()],
    ] {
        for tag in ["table", "view"] {
            let answer_nodes = tables::implied_bodies(tag, &children, span, 71);
            let (tree, lists) = crate::attribute_projection::tree(&children);
            let mut runs = vec![0u8; tree.len() / 9];
            let mut pending = Vec::new();
            if let Some(nodes) = &answer_nodes {
                pending.push((0, nodes.as_slice()))
            }
            while let Some((id, nodes)) = pending.pop() {
                let (_, indexes, subs) = &lists[id];
                let mut j = 0;
                for node in nodes {
                    if let Node::Element {
                        tag,
                        children,
                        span: s,
                        instance,
                        ..
                    } = node
                    {
                        if tag == "tbody" {
                            assert_eq!((*s, *instance), (span, 71));
                            runs[indexes[j]] = u8::try_from(children.len()).unwrap();
                            j += children.len();
                            continue;
                        }
                    }
                    for (&child, list) in subs[j].iter().zip(node.child_lists()) {
                        pending.push((child, list))
                    }
                    j += 1;
                }
                assert_eq!(j, indexes.len());
            }
            answer(
                "body",
                format!(
                    "cl_attributes_bodies_case(tag:{},tree:{},ok:{},runs:{})",
                    lit(tag),
                    lit(tree),
                    u32::from(answer_nodes.is_some()),
                    lit(runs)
                ),
            );
        }
    }
}
#[test]
fn explicit() {
    for s in [
        "",
        "pancancel=?",
        "a=1|pancancel=?|pan=?",
        "pan=?|pancancel=?|gesture=?",
        "gesture=?|pancancel=?",
        "-exact-safe-area=none",
        "-exact-safe-area=auto|navigationKey=?",
        "role=tabpanel|-exact-safe-area=?",
        "role=?|-exact-safe-area=?",
        "navigationKey=?|-exact-safe-area-ignore=bottom align bottom",
        "navigationKey=?|-exact-safe-area-ignore=top align bottom",
        "navigationKey=?|-exact-safe-area-ignore=?",
        "navigationBack=?|-exact-safe-area-ignore=top",
        "-exact-safe-area-ignore=?|-exact-safe-area=?",
        "-exact-safe-area-ignore=left|-exact-safe-area-ignore=bottom align bottom|navigationKey=?",
    ] {
        let a = attrs(s);
        let data = Stream::attrs(&a);
        for (i, e) in [
            crate::attrs::check_layout_pan(&a).err(),
            crate::attrs::check_owner_clearance(&a).err(),
        ]
        .into_iter()
        .enumerate()
        {
            let p = e
                .as_ref()
                .map_or(0, |e| data.offsets[e.span.line as usize - 1]);
            answer(
                "explicit",
                format!(
                    "cl_attributes_attr_case(a:{},kind:{i},pos:{p},msg:{})",
                    lit(&data.data),
                    diag(e)
                ),
            );
        }
    }
    for tag in ["dialog", "button", "é"] {
        for s in ["toggle=?", "popover=false|toggle=?", "press=?"] {
            let a = attrs(s);
            let last = a.last().unwrap();
            let e = handlers::unheard_toggle(tag, &a, last);
            answer(
                "toggle",
                format!(
                    "cl_attributes_toggle_case(tag:{},a:{},name:{},msg:{})",
                    lit(tag),
                    lit(Stream::attrs(&a).data),
                    lit(&last.name),
                    diag(e)
                ),
            );
        }
    }
}
#[test]
fn navigation() {
    use crate::attribute_projection::leaves;
    use routes::NavPlace::*;
    let span = Span::at(21, 3, 6, 9);
    for (i, place) in [
        Outside,
        RootChild(vec![], vec![]),
        TabbedRootChild(vec![], vec![]),
        PanelChild(vec![], vec![]),
        InRoot(vec![], vec![]),
        InRoute(Some("x".into())),
        InRoute(None),
    ]
    .iter()
    .enumerate()
    {
        for s in [
            "",
            "navigationKey=?",
            "navigationKey=?|navigationBack=?",
            "navigationKey=?|navigationPresentation=modal",
            "navigationKey=?|navigationPresentation=modal|background-color=?",
            "navigationPresentation=modal|navigationKey=?|navigationPresentation=?",
            "id=x",
            "id=x|id=y",
            "id=?",
            "navigationSplit=placeholder",
            "foo=x|navigationSplit=?|navigationSplit=placeholder",
        ] {
            let a = attrs(s);
            let d = Stream::attrs(&a);
            let mut flags = place.is_route(&a) as u32;
            for x in [
                place.unnamed(false, &a, span).is_some(),
                place.unnamed(true, &a, span).is_some(),
                place.sheet_page(&a, span).is_some(),
                place.primary_scroll(&a),
            ] {
                flags = flags * 2 + x as u32;
            }
            let p = routes::split_placeholder(&a)
                .map(|a| d.offsets[a.span.line as usize - 1])
                .unwrap_or(u32::MAX);
            answer(
                "nav",
                format!(
                    "cl_attributes_nav(place:{},known:{},a:{},p:{p},flags:{flags})",
                    i.min(5),
                    i == 5,
                    lit(d.data)
                ),
            );
        }
    }
    let choice = |a, b| {
        Expr::Ternary(
            Box::new(Expr::Bool(true, span)),
            Box::new(a),
            Box::new(b),
            span,
        )
    };
    let x = Expr::Str("x".into(), span);
    let y = Expr::Str("y".into(), span);
    let open = Expr::Ident("z".into(), span);
    for e in [
        x.clone(),
        y.clone(),
        open.clone(),
        choice(x.clone(), open),
        choice(x.clone(), y.clone()),
        choice(y.clone(), y.clone()),
        choice(y.clone(), choice(y, x)),
    ] {
        let r = routes::matches_id(&e, "x").map(u32::from).unwrap_or(2);
        answer(
            "id",
            format!("cl_matches_id(leaves:{},name:b\"x\")=={r}", lit(leaves(&e))),
        );
    }
}
#[test]
fn policy() {
    use exact_plan::{ActivatePolicy as A, PaintPolicy as P, RenderPolicy as R};
    for s in ["","render=client","activate=idle","activate=never","activate=interaction","render=build","render=build|pages=?","render=cached|paint=boot","render=request|paint=boot|paint=settled","paint=boot","render=build|paint=boot","pages=?","activate=bad","paint=idle","render=request|render=client|pages=?","scroll=?|render=?","x=?","pages=?|render=cached|detents=?|width=?|minWidth=?|minPane=?|maxPane=?|empty=?|pending=?|window=?"]{
        for pattern in ["/simple","/a/:x"]{
            let mut fields=attrs(s);
            for f in &mut fields{if let Expr::Str(v,sp)=&f.value{f.value=Expr::Ident(v.clone(),*sp)}else{f.value=Expr::Bool(false,f.span)}}
            let stream=crate::attribute_projection::policy_stream(&fields);
            let row=contract_syntax::RouteDecl{name:"shop".into(),pattern:pattern.into(),parent:None,tab:false,notfound:false,split:false,presentation:None,component:None,path_params:vec![],query_params:vec![],guard:None,fields,span:Span::at(100,0,1,1)};
            let (flags,p,msg)=match routes::attribute_policy(&row){
                Ok((r,a,b))=>{
                    let x=match r{R::Client=>0,R::Build=>1,R::Cached=>2,R::Request=>3};
                    let y=match a{A::Inferred=>0,A::Idle=>1,A::Never=>2,A::Interaction=>3};
                    (x*8+y*2+u32::from(b==P::Boot),0,diag(None))
                }
                Err(e)=>{
                    let p=if e.span==row.span{u32::MAX}else{stream.offsets[e.span.line as usize-1]};
                    (0,p,diag(Some(e)))
                }
            };
            answer("policy",format!("cl_attributes_policy(pattern:{},a:{},flags:{flags},p:{p},msg:{msg})",lit(pattern),lit(stream.data)));
        }
    }
}
#[test]
fn live() {
    let source = real_action();
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let err = lower_all(&checked, &analysis, None, false, Profile::Web, None)
        .err()
        .unwrap();
    assert_eq!(err[0].id, "lower-reorder-key");
}
pub(crate) fn observe(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    registered(l,scope);
    role_cases(l,scope);
    match_frames(l,scope);
    bytecode(l, scope);
    subjects(l, scope);
    scoped_subjects(l);
    transfer(l, scope);
    drag(l);
    handler_lookup(l,scope);
    let accessory = attrs("navigationTabAccessory=#3").pop().unwrap();
    let err = l
        .attr(
            "view",
            None,
            &accessory,
            scope,
            0,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut None,
            None,
            &[],
        )
        .unwrap_err();
    assert_eq!(err.id, "lower-attr-value");
    assert!(err.message.contains("takes a bool expression"));
    let number = Expr::Number(12., accessory.span);
    let code = crate::attrs::compile_positional_prop(
        l,
        "text",
        &number,
        exact_kernel_style::PropId::Text,
        scope,
        0,
    )
    .unwrap();
    let mut asm = exact_plan::asm::Asm::new();
    asm.number(12.).call(exact_plan::Stdlib::ToString);
    assert_eq!(code, l.b.code(asm));
    for i in [0, 1, 9, 10, 100, u32::MAX as usize] {
        assert_eq!(handlers::argument_name(i), format!("arg{i}"));
    }
    for event in ["press", "keydown", "navigate"] {
        let mut a = attrs("press=?").pop().unwrap();
        a.value = Expr::Ident("moved".to_owned(), a.span);
        let err = l
            .handler("button", event, None, &a, scope, 0, &mut Vec::new())
            .unwrap_err();
        assert_eq!(err.id, "lower-handler-arity");
        answer(
            "aritymsg",
            format!(
                "cl_attributes_arity_error(event:{},msg:{})",
                lit(event),
                diag(Some(err))
            ),
        );
    }
    let before = std::mem::take(&mut l.inherited_styles);
    let mut outer=attrs("color=red|color-scheme=dark|direction=ltr|accent-color=red|font-size=#10|font-family=a|font-style=italic|font-weight=#700|line-height=#1|letter-spacing=#2|text-align=center|width=#3");
    let mut inner = attrs("color=blue|direction=rtl|direction=ltr");
    for (i, a) in outer.iter_mut().chain(&mut inner).enumerate() {
        a.span = Span::at(1 + u32::try_from(i).unwrap(), 2, 3, 7);
    }
    l.inherited_styles = vec![outer, inner];
    let all: Vec<_> = l.inherited_styles.iter().flatten().cloned().collect();
    let frames = lit(Stream::attrs(&all).data);
    for tag in [
        "view", "text", "strong", "em", "time", "p", "button", "link", "input", "textarea",
        "select", "progress", "svg",
    ] {
        for parent in ["view", "p", "text", "strong", "em", "time"] {
            let existing = if parent == "text" {
                attrs("color=blue|font-weight=#500")
            } else {
                vec![]
            };
            let selected = l.with_style_defaults(tag, Some(parent), &existing);
            assert!(selected.iter().all(|a| !a.written));
            let ordinals: Vec<_> = selected.iter().map(|a| u8::try_from(a.span.line - 1).unwrap()).collect();
            answer(
                "defaults",
                format!(
                    "cl_attributes_defaults(tag:{},parent:{},existing:{},frames:{frames},ord:{})",
                    lit(tag),
                    lit(parent),
                    lit(Stream::attrs(&existing).data),
                    lit(ordinals)
                ),
            );
        }
    }
    l.inherited_styles = before;
    for (tag, event, control) in [
        ("textarea", "submit", "field"),
        ("view", "beforeinput", ""),
        ("view", "selectionchange", ""),
        ("p", "selectionchange", ""),
        ("text", "selectionchange", ""),
        ("textarea", "beforeinput", "markdown"),
        ("input", "beforeinput", "field"),
        ("button", "press", ""),
    ] {
        let a = attrs("event=true").pop().unwrap();
        let err = l
            .handler(tag, event, Some(control), &a, scope, 0, &mut Vec::new())
            .unwrap_err();
        let mut selected=a.clone();
        selected.name=event.into();
        let selected_err=l.attr(tag,Some(control),&selected,scope,0,&mut Vec::new(),&mut Vec::new(),&mut None,None,&[]).unwrap_err();
        answer("attr_event",format!(
            "cl_attributes_attr_event(tag:{},event:{},control:{},msg:{})",
            lit(tag),lit(event),lit(control),diag(Some(selected_err))));
        let msg = if err.id == "lower-handler" {
            diag(None)
        } else {
            diag(Some(err))
        };
        answer(
            "handler",
            format!(
                "cl_attributes_event(tag:{},event:{},control:{},msg:{msg})",
                lit(tag),
                lit(event),
                lit(control)
            ),
        );
    }

    let mut a = attrs("pan=?").pop().unwrap();
    for (name, event) in [
        ("moved", "pan"),
        ("moved", "reorderdrop"),
        ("missing", "press"),
    ] {
        a.value = Expr::Ident(name.into(), a.span);
        let mut published = Vec::new();
        let err = l
            .handler("list", event, None, &a, scope, 0, &mut published)
            .err();
        if name == "missing" {
            answer(
                "action",
                format!(
                    "cl_attributes_action_case(name:{},form:1,ai:4294967295,msg:{})",
                    lit(name),
                    diag(err)
                ),
            );
        } else {
            assert_eq!(published.len(), usize::from(err.is_none()));
            answer(
                "payload",
                format!(
                    "cl_attributes_payload_case(event:{},msg:{})",
                    lit(event),
                    diag(err)
                ),
            );
        }
    }
    let a = attrs("press=true").pop().unwrap();
    let err = l
        .handler("button", "press", None, &a, scope, 0, &mut Vec::new())
        .err();
    answer(
        "action",
        format!(
            "cl_attributes_action_case(name:b\"\",form:0,ai:4294967295,msg:{})",
            diag(err)
        ),
    );

    for (tag, word) in [
        ("image", "src=x"),
        ("view", "src=x"),
        ("view", "message=?"),
        ("view", "load=?"),
        ("view", "sandbox=x"),
        ("view", "alt=x"),
        ("view", "mask=x"),
        ("view", "description=x"),
        ("head", "height=#5"),
        ("view", "document=true"),
        ("head", "status=#400"),
        ("head", "status=#404"),
        ("head", "status=#410"),
        ("head", "status=#503"),
        ("input", "text-transform=x"),
        ("textarea", "text-transform=x"),
        ("view", "selectionchange=?"),
        ("view", "markup=x"),
        ("view", "mode=x"),
    ] {
        let a = attrs(word).pop().unwrap();
        let err = l
            .attr(
                tag,
                None,
                &a,
                scope,
                0,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut None,
                None,
                &[],
            )
            .err();
        let (kind, bits) = match &a.value {
            Expr::Number(n, _) => (4, n.to_bits()),
            _ => (0, 0),
        };
        let only = svg::svg_only_prop(&a.name);
        let hint = lint::react_native(&a.name).unwrap_or_default();
        answer("guard",format!("cl_attributes_guard_case(tag:{},name:{},only:{only},hint:{},kind:{kind},bits:{bits},msg:{})",lit(tag),lit(&a.name),lit(hint),diag(err)));
    }
    handler_bound(l,scope);
    control_guards(l,scope);
    transfer_prefix(l,scope);
    path_ops(l,scope);
    ordinary_rows(l,scope);
    handler_literals(l,scope);
    checked_paths(l,scope);
}
fn bytecode(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    use crate::match_view::{ArmBindingSource as Source, MatchSubject as Subject};
    use contract_syntax::ast::vnext::MatchPattern;
    use contract_types::Ty;
    use exact_plan::{asm::Asm, MutationsId, ResourcesId, SlotsId};
    let (ri, mi) = (l.resources.len(), l.mutations.len());
    assert_eq!(mi, l.mutation_slots.len());
    l.resources.push(ResourcesId(17));
    l.mutations.push(MutationsId(23));
    l.mutation_slots.push(SlotsId(29));
    for (i, subject) in [
        Subject::Resource {
            index: ri,
            ok_ty: Ty::Number,
            gate: None,
        },
        Subject::Mutation {
            index: mi,
            ok_ty: Ty::Number,
        },
        Subject::TaggedEnum {
            name: "Shape".into(),
        },
        Subject::StringEnum,
        Subject::Resource {
            index: ri,
            ok_ty: Ty::Number,
            gate: Some(Expr::Bool(true, Span::default())),
        },
    ]
    .iter()
    .enumerate()
    {
        for variant in ["Pending", "Failed", "Idle", "Ok", "Other"] {
            let pattern = MatchPattern::Variant {
                qualifier: None,
                variant: variant.into(),
                bindings: vec![],
            };
            let sid = l.b.str(variant).0;
            let mut asm = Asm::new();
            match_view::emit_pattern_cond(
                l,
                &mut asm,
                subject,
                &pattern,
                scope,
                &mut 0,
                &mut |_, a, _, _| {
                    a.bool(false);
                    Ok(())
                },
            )
            .unwrap();
            answer(
                "pattern",
                format!(
                    "cl_attributes_asm(kind:{},pattern:2,variant:{},gate:{},id:{sid},expected:{})",
                    i % 4,
                    lit(variant),
                    i == 4,
                    lit(asm.finish())
                ),
            );
        }
    }
    let sid = l.b.str("same").0;
    for (i, pattern) in [
        MatchPattern::Wildcard,
        MatchPattern::StrLits(vec![]),
        MatchPattern::StrLits(vec!["same".into(), "same".into()]),
    ]
    .iter()
    .enumerate()
    {
        let mut asm = Asm::new();
        match_view::emit_pattern_cond(
            l,
            &mut asm,
            &Subject::StringEnum,
            pattern,
            scope,
            &mut 0,
            &mut |_, a, _, _| {
                a.bool(false);
                Ok(())
            },
        )
        .unwrap();
        answer("pattern",format!("cl_attributes_asm(kind:3,pattern:{},variant:b\"\",gate:false,id:{sid},expected:{})",[0,1,3][i],lit(asm.finish())));
    }
    for (i, source) in [
        Source::Subject,
        Source::MutationOk(mi),
        Source::ResourceFailure(ri),
        Source::MutationFailure(mi),
        Source::EnumField(4),
    ]
    .iter()
    .enumerate()
    {
        let mut asm = Asm::new();
        match_view::emit_arm_binding_value(
            l,
            &mut asm,
            source,
            &Ty::Number,
            scope,
            &mut 0,
            &mut |_, a, _, _| {
                a.bool(false);
                Ok(())
            },
        )
        .unwrap();
        answer(
            "binding",
            format!(
                "cl_attributes_asm(kind:{i},pattern:4,variant:b\"\",gate:false,id:0,expected:{})",
                lit(asm.finish())
            ),
        );
    }
    l.resources.pop();
    l.mutations.pop();
    l.mutation_slots.pop();
}

#[test]
fn arity() {
    use contract_types::Ty;
    for (event, control) in [
        ("press", ""),
        ("beforeinput", "field"),
        ("selectionchange", "markdown"),
        ("navigate", "iframe"),
        ("navigate", ""),
        ("pan", ""),
        ("reorderdrop", ""),
        ("keydown", ""),
    ] {
        for (ty, last, value) in [
            (0, "", Ty::String),
            (12, "", Ty::Unknown),
            (10, "KeyboardEvent", Ty::Record("KeyboardEvent".into())),
        ] {
            for count in 0..=4 {
                for given in 0..=1 {
                    let p = vec![value.clone(); count];
                    let good = contract_analyze::handler_accepts(
                        contract_syntax::typed_event(event, Some(control)),
                        given,
                        &p,
                    );
                    answer("arity",format!("cl_attributes_arity_case(event:{},control:{},last:{},given:{given},count:{count},ty:{ty},expected:{})",lit(event),lit(control),lit(last),u32::from(!good)));
                }
            }
        }
    }
}

fn transfer(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    for spec in [
        "",
        "text",
        "text|html",
        "html|text",
        "text|text",
        "html",
        "type|text",
        "data|text|type",
        "other",
        "text|other",
        "text|?",
        "?",
        "!",
    ] {
        let span = Span::at(20, 1, 1, 1);
        let mut fields = Vec::new();
        let mut stream = Stream::new();
        for (i, key) in spec.split('|').filter(|s| !s.is_empty()).enumerate() {
            let at = Span::at(u32::try_from(i).unwrap() + 1, 1, 1, 1);
            let value = Expr::Str("x".into(), at);
            if key=="?" {stream.push("",&Expr::Ident(String::new(),at))}else{stream.push(key,&value)}
            fields.push(if key == "?" {
                value
            } else {
                Expr::NamedArg(key.into(), Box::new(value), at)
            });
        }
        let call = if spec == "!" { "wrong" } else { "DataTransfer" };
        let a = Attr {
            name: "dataTransfer".into(),
            value: Expr::Call(call.into(), fields, span),
            span,
            written: true,
        };
        let mut bound = Vec::new();
        let error = l
            .attr(
                "view",
                None,
                &a,
                scope,
                0,
                &mut bound,
                &mut Vec::new(),
                &mut None,
                None,
                &[],
            )
            .err();
        let at = error.as_ref().map(|e| e.span.line).unwrap_or(0);
        let published: Vec<u8> = bound
            .iter()
            .map(|b| {
                u8::try_from(crate::vocab::TRANSFER_FIELDS
                    .iter()
                    .position(|(_, p)| *p as u16 == b.id)
                    .unwrap()).unwrap()
            })
            .collect();
        answer(
            "transfer",
            format!(
                "cl_attributes_transfer_case(call:{},fields:{},published:{},at:{at},msg:{})",
                lit(call),
                lit(stream.data),
                lit(published),
                diag(error)
            ),
        );
    }
}

#[test]
fn metadata() {
    use contract_syntax::{BinOp, RouteDecl, RoutesDecl};
    let mut file = contract_syntax::parse(real_action()).unwrap();
    let span = Span::default();
    for h in ["", "back=?", "back=?|back=xyz", "back=go", "shell=?"] {
        for spec in ["", "scroll=first|scroll=second", "other=x", "presentation"] {
            let mut rows = Vec::new();
            for (i, s) in ["other=x", spec].into_iter().enumerate() {
                let presentation = (s == "presentation").then(|| "modal".to_owned());
                let fields = if presentation.is_some() {
                    vec![]
                } else {
                    attrs(s)
                };
                rows.push(RouteDecl {
                    name: format!("r{i}"),
                    pattern: "/".into(),
                    parent: None,
                    tab: false,
                    notfound: false,
                    split: false,
                    presentation,
                    component: None,
                    path_params: vec![],
                    query_params: vec![],
                    guard: None,
                    fields,
                    span,
                });
            }
            let header = Stream::attrs(&attrs(h));
            let mut dir = Vec::new();
            let mut data = Vec::new();
            for row in &rows {
                let stream = Stream::attrs(&row.fields);
                dir.extend((u32::try_from(stream.data.len()).unwrap()).to_le_bytes());
                dir.push(2 * row.presentation.is_some() as u8);
                data.extend(stream.data);
            }
            file.routes = Some(RoutesDecl {
                slot: "nav".into(),
                fields: attrs(h),
                rows,
                redirects: vec![],
                span,
            });
            let (n, back) = match routes::DeclaredRoutesMeta::from_file(&file) {
                None => (0, u32::MAX),
                Some(m) => {
                    assert_eq!(m.slot, "nav");
                    if let Some((name, value)) = m.scrolls.first() {
                        assert_eq!(name, "r1");
                        assert!(matches!(value,Expr::Str(s,_) if s=="first"));
                    }
                    (
                        1 + 2 * m.scrolls.len(),
                        if m.back == "go" { 0 } else { u32::MAX },
                    )
                }
            };
            answer(
                "meta",
                format!(
                    "cl_attributes_meta(header:{},rows:{},fields:{},n:{n},back:{back})",
                    lit(header.data),
                    lit(dir),
                    lit(data)
                ),
            );
        }
    }
    for field in ["stack", "name", "id"] {
        let member = Expr::Member(Box::new(Expr::Ident("e".into(), span)), field.into(), span);
        answer(
            "stack",
            format!(
                "cl_is_stack_list(kind:2,field:{},slot:b\"nav\",arg:b\"\",count:0,ident:false)=={}",
                lit(field),
                routes::is_stack_list(&member, "nav")
            ),
        );
        for count in 0..=2 {
            for arg in ["nav", "else"] {
                let call = Expr::Call(
                    field.into(),
                    vec![Expr::Ident(arg.into(), span); count],
                    span,
                );
                answer("stack",format!("cl_is_stack_list(kind:1,field:{},slot:b\"nav\",arg:{},count:{count},ident:true)=={}",lit(field),lit(arg),routes::is_stack_list(&call,"nav")));
            }
        }
        let text = Expr::Str("x".into(), span);
        for rev in [false, true] {
            for equal in [true, false] {
                let (l, r, left, right, a, b, side) = if rev {
                    (&text, &member, 2, 1, "x", field, 1)
                } else {
                    (&member, &text, 1, 2, field, "x", 2)
                };
                let e = Expr::Binary(
                    if equal { BinOp::Eq } else { BinOp::Ne },
                    Box::new(l.clone()),
                    Box::new(r.clone()),
                    span,
                );
                let found = routes::route_arm_match(&e);
                let want = if found.as_deref() == Some("x") {
                    side
                } else {
                    0
                };
                answer("routearm",format!("cl_route_arm_match(equal:{equal},left:{left},right:{right},a:{},b:{})=={want}",lit(a),lit(b)));
            }
        }
    }
}

fn subjects(l: &Lowerer<'_>, scope: &contract_types::Scope) {
    use contract_syntax::ast::vnext::OutcomeSubject;
    let at = Span::at(1, 1, 1, 1);
    let span = Span::at(2, 1, 1, 1);
    for mode in 0..3 {
        for (inferred, display, expr) in [
            (0, "number", Expr::Number(1.0, at)),
            (3, "", Expr::Str("x".into(), at)),
        ] {
            let outcome = (mode != 0).then(|| OutcomeSubject {
                name: "missing".into(),
                is_mutation: mode == 2,
                gate: None,
            });
            let result = match_view::classify_subject(l, &expr, outcome.as_ref(), scope, span);
            let (kind, pos, msg) = match result {
                Ok(match_view::MatchSubject::StringEnum) => (3, 0, diag(None)),
                Ok(_) => unreachable!(),
                Err(e) => (u32::MAX, u32::from(e.span.line == 1), diag(Some(e))),
            };
            answer("subject",format!("cl_attributes_subject_case(mode:{mode},inferred:{inferred},display:{},kind:{kind},pos:{pos},msg:{msg})",lit(display)));
        }
    }
}

fn drag(l: &mut Lowerer<'_>) {
    use contract_types::Ty;
    use exact_plan::{Opcode, Stdlib, asm::Asm};
    let span = Span::at(5, 6, 7, 8);
    for list in 0..3 {
        for (element, ty) in [Ty::Number, Ty::String, Ty::Unknown].into_iter().enumerate() {
            let ty = match list {
                1 => Ty::List(Box::new(ty)),
                2 => Ty::BoundedList(Box::new(ty), 8),
                _ => ty,
            };
            let mut depth = 11;
            let mut asm = Asm::new();
            let error = crate::attrs::attribute_drag(l, span, &ty, &mut asm, &mut depth).err();
            if let Some(e) = &error {
                assert_eq!(e.span, span);
                assert_eq!(depth, 11);
            } else {
                assert_eq!(depth, 13);
                let mut expected = Asm::new();
                let end = expected.label();
                expected.each_item(Opcode::Map, end);
                expected.load_local(11);
                expected.call(Stdlib::EncodeURIComponent);
                expected.str(l.b.str("\n"));
                expected.simple(Opcode::Concat);
                expected.place(end);
                expected.str(l.b.str(""));
                expected.call(Stdlib::Join);
                let code=l.b.code(asm);
                assert_eq!(code, l.b.code(expected));
                let nl=l.b.str("\n").0;
                let empty=l.b.str("").0;
                let at=code.offset as usize;
                answer("drag_bytes",format!("cl_attributes_drag_bytes(start:0,nl:{nl},empty:{empty},expected:{})",lit(&l.b.plan().code[at..at+code.len as usize-1])));
                let mut nested=Asm::new();
                nested.bool(false);
                let start=nested.position();
                crate::attrs::attribute_drag(l,span,&ty,&mut nested,&mut 11).unwrap();
                let bytes=nested.finish();
                answer("drag_bytes",format!("cl_attributes_drag_bytes(start:{start},nl:{nl},empty:{empty},expected:{})",lit(&bytes[start as usize..bytes.len()-1])));
            }
            answer("drag", format!("cl_attributes_drag_case(list:{list},element:{element},msg:{})", diag(error)));
        }
    }
}

fn handler_lookup(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    let saved = std::mem::take(&mut l.action_names);
    let mut keys = Stream::new();
    let mut ids = Vec::new();
    let mut a = attrs("reorderdrop=?").pop().unwrap();
    let mut seed = 1153u32;
    for key in ["a", "moved", "\0", "é", "x", "z", "", "a1", "α", "🙂"] {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let id = (seed >> 30) as usize;
        keys.push(key, &Expr::Ident(String::new(), a.span));
        ids.push(u8::try_from(id).unwrap());
        l.action_names.insert(key, id);
        for name in [key, "moved", "unknown"] {
            a.value = Expr::Ident(name.to_owned(), a.span);
            let mut rows = Vec::new();
            let error = l.handler("list", "reorderdrop", None, &a, scope, 0, &mut rows).err();
            assert_eq!(rows.len(), usize::from(error.is_none()));
            answer("lookup", format!("cl_attributes_lookup_case(names:{},ids:{},name:{},msg:{})",
                lit(&keys.data), lit(&ids), lit(name), diag(error)));
        }
    }
    l.action_names = saved;
}


fn role_cases(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    use exact_kernel_style::PropId;
    let at = Span::at(17, 1, 1, 1);
    let span = Span::at(26, 1, 1, 1);
    for (role, tag, name, prop) in [
        (5, "view", "navigationTabAccessory", PropId::ToolbarPlacement),
        (6, "link", "window", PropId::Target),
    ] {
        let mut values = vec![Expr::Bool(false, span), Expr::Bool(true, span)];
        for bits in [0, (-0.0f64).to_bits(), f64::INFINITY.to_bits(), f64::NEG_INFINITY.to_bits(), f64::NAN.to_bits(), 1] {
            values.push(Expr::Number(f64::from_bits(bits), span));
        }
        if role==5 {
            values.push(Expr::Unary(contract_syntax::UnOp::Neg, Box::new(Expr::Number(1.,span)),span));
        }
        for word in ["", "tab-accessory", "bottom", "auto", "reuse", "new", "NEW", "x\0é"] {
            values.push(Expr::Str(word.into(), span));
        }
        for value in values {
            let a = Attr {name:name.into(), span:at, value, written:true};
            let mut rows = Vec::new();
            let error = l.attr(tag,None,&a,scope,0,&mut rows,&mut vec![],&mut None,None,&[]).err();
            let (kind,word)=match &a.value {
                Expr::Str(s,_) => (1,s.as_str()),
                Expr::Bool(b,_) => (2+u32::from(*b),""),
                Expr::Number(..) => (4,""),
                Expr::Unary(..) => (5,"number"),
                _=>unreachable!(),
            };
            let (output,bytes)=if let Some(e)=&error {
                assert_eq!(e.span,if role==6 || kind==5 {at}else{span});
                assert!(rows.is_empty());
                (0,diag(error))
            } else {
                assert_eq!(rows.len(),1);
                assert_eq!(rows[0].id,prop as u16);
                assert!(rows[0].written);
                let text=["","tab-accessory","_exact_auto","_exact_reuse","_exact_new"].into_iter().find(|s|{
                    let (code,_)=l.typed_code(&Expr::Str((*s).into(),span),scope,0).unwrap();
                    code==rows[0].expr
                }).unwrap();
                (role,lit(text))
            };
            answer("rewrite",format!("cl_attributes_rewrite_case(role:{role},kind:{kind},word:{},tag:{output},expected:{bytes})",lit(word)));
        }
    }
}


fn handler_bound(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    let a = Span::at(51, 1, 1, 1);
    let b = Span::at(52, 1, 1, 1);
    let mut attr = attrs("press=?").pop().unwrap();
    let mut published = Vec::new();
    for word in ["", "hi", "é", "hi", "a\0b"] {
        let args = vec![Expr::Str(word.into(), a), Expr::None(b)];
        let codes: Vec<_> = args.iter().map(|e| l.expr_code(e,scope,0).unwrap()).collect();
        attr.value = Expr::Call("moved".to_owned(), args, attr.span);
        let before = published.len();
        l.handler("button", "press", None, &attr, scope, 0, &mut published).unwrap();
        assert_eq!(published.len(), before + 1);
        let (_,action,bound) = published.last().unwrap();
        assert_eq!(*action,l.actions[0]);
        assert_eq!(bound,&codes);
        answer("publish",format!(
            "cl_attributes_bound(action:{},first:{},second:{},expected:{})",
            action.0,words(&[codes[0].offset,codes[0].len]),words(&[codes[1].offset,codes[1].len]),
            words(&[bound[0].offset,bound[0].len,bound[1].offset,bound[1].len])));
    }
    for i in 0..2 {
        let mut args=vec![Expr::Str("x".into(),a),Expr::None(b)];
        let span=[a,b][i];
        args[i]=Expr::NamedArg("bad".to_owned(),Box::new(Expr::None(span)),span);
        attr.value=Expr::Call("moved".into(),args,attr.span);
        let before=published.len();
        let err=l.handler("button","press",None,&attr,scope,0,&mut published).unwrap_err();
        assert_eq!(err.id,"lower-named-argument");
        assert_eq!(err.span,span);
        assert_eq!(published.len(),before);
    }
}

#[test]
fn handler_events() {
    let events = exact_plan::EventKind::ALL.into_iter().map(|kind|kind.name());
    for name in events.chain(["", "Press", "keydown", "pancance", "pan\0", "雪", "press ", "onpress"]) {
        let wire=handlers::event_wire(name).map_or(u32::MAX,u32::from);
        answer("event_wire",format!("cl_handlers_kind(name:{})=={wire}",lit(name)));
    }
}
