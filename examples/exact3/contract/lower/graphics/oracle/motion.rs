use contract_syntax::{KeyframeDecl, KeyframesDecl};
use serde_json::json;

fn input(i: usize, k: &str, v: &str) -> Attr {
    let span = Span::at(u32::try_from(i).unwrap() + 1, 2, 3, 0);
    let value = match v {
        "?" => Expr::Ident("dynamic".into(), span),
        "#" => Expr::Number(3.25, span),
        "! " => Expr::Ternary(
            Box::new(Expr::Ident("reduced".into(), span)),
            Box::new(Expr::Str("none".into(), span)),
            Box::new(Expr::None(span)),
            span,
        ),
        _ => Expr::Str(v.into(), span),
    };
    Attr {
        name: k.into(),
        value,
        span,
        written: i % 2 == 1,
    }
}

pub(crate) fn live(l: &mut Lowerer) {
    static RUN: std::sync::Once = std::sync::Once::new();
    RUN.call_once(||{
        let prior=std::mem::take(&mut l.keyframes);
        for (name,prop) in [("spin",Property::Rotate),("grow",Property::R),("slide",Property::X),("shade",Property::Color)]{
            l.keyframes.insert(name.into(),vec![prop]);
        }
        let mut names=String::new();
        let mut decls=Vec::new();
        for (name,props) in &l.keyframes {
            decls.extend([u32::try_from(names.len()).unwrap(),u32::try_from(name.len()).unwrap(),1u32<<(props[0] as u32)]);
            names.push_str(name);
        }
        for s in ["none","spin","slide 1s","grow 1s","shade 3s","spin 0.2s, grow 1s","missing 1s","spin 1s infinite","grow 2s paused","spin 5s, slide 3s infinite","spin 4s 3s 1s","-1s spin","spin,,grow","spin 2s 3s 4s","spin 2s ease ease","spin 2s steps(3)"]{
            let value=input(0,"animation",s).value;
            let reason=animation_reason(&exact_kernel_style::StyleValueError::BadAnimation{style:exact_kernel_style::StyleId::Animation},&value);
            println!("VECTOR {}",json!(["grammar",s,reason]));
            for (phase,tag) in [(0,"rect"),(0,"circle"),(0,"box"),(1,""),(2,"")]{
                let r=match phase{0=>l.check_animation_names(tag,&value),1=>l.check_timeline_rows(&value),_=>exit_ends(&value)};
                let err=r.err().map(|e|(e.id,e.message));
                println!("VECTOR {}",json!(["motion",phase,tag,s,names,decls,err]));
            }
        }
        for s in ["?","auto"," AUTO "," -exact-clock(t)","-exact-clock","scroll()"]{
            for k in ["animation","animation-timeline"] {
                println!("VECTOR {}",json!(["timeline",k,s,timeline_bound(&[input(0,k,s)])]));
            }
        }
        for spec in [
            "", "foo=x;animation=spin","animation-name=spin","animation-duration=2s",
            "animation-name=spin,grow,none,slide;animation-duration=2s,4s;animation-delay=-1s",
            "foo=keep;animation=spin 1s;animation-delay=3s;bar=tail",
            "animation=spin, grow;animation-duration=1s,2s;animation-name=slide",
            "animation=spin;animation-name=none;animation-duration=oops",
            "animation=spin;animation-name=none;animation-duration=2s",
            "animation-name=spin,slide;animation-duration=4s,bad;animation-fill-mode=invalid",
            "animation=none;animation-direction=wrong","animation=?;animation-duration=1s",
            "animation=! ;animation-name=spin;animation-duration=1s",
            "animation-name=spin;animation-duration=?","animation=spin 2s;animation-play-state=?",
            "animation-name=spin,slide;animation-duration=?","animation=spin,slide;animation-delay=?",
            "animation=spin 2s 3s 4s;animation-delay=?","animation-name=spin;animation-delay=-1s",
            "animation-name=spin;animation-iteration-count=#","animation-name=spin;animation-duration=-1s",
            "animation-name=spin;animation-timing-function=cubic-bezier(0.2, 0, 0, 1)",
            "animation-name=spin;animation-timing-function=steps(3);animation-direction=alternate;animation-fill-mode=both;animation-play-state=paused",
            "animation=spin 2s ease 1s infinite reverse both paused;animation-delay=?",
            "animation-name=spin;animation-direction=wrong","animation-name=spin;animation-play-state=x",
            "animation-name=spin;animation-iteration-count=x","animation-name=spin;animation-timing-function=x",
            "animation-name=spin;animation-duration=2s;animation-duration=3s",
            "animation=name;animation=other;animation-duration=3s","animation-name=spin;animation-delay=! ",
        ]{
            let a=spec.split(';').filter_map(|s|s.split_once('=')).enumerate().map(|(i,(k,v))|input(i,k,v)).collect::<Vec<_>>();
            let result=match l.compose_animation(&a){
                Ok(None)=>json!(null),
                Err(e)=>json!([e.span.line,e.message]),
                Ok(Some(out))=>{
                    let last=out.last().unwrap();
                    let (rm,v)=match &last.value {Expr::Ternary(_,_,no,at)=>(at.line,no.as_ref()),v=>(0,v)};
                    let parts=match v {
                        Expr::Str(t,_)=>json!(t),
                        Expr::Template(parts,_)=>json!(parts.iter().step_by(2).map(|p|match p{
                            TemplatePart::Text(s)=>json!([0,s]),
                            TemplatePart::Expr(Expr::Ternary(_,_,no,at))=>{let Expr::Str(v,_)=no.as_ref() else {panic!()};json!([at.line,v])},
                            TemplatePart::Expr(e)=>json!([e.span().line,null]),
                        }).collect::<Vec<_>>()),
                        _=>panic!()
                    };
                    json!([last.span.line,rm,last.written,parts,out[..out.len()-1].iter().map(|a|a.span.line).collect::<Vec<_>>()])
                }
            };
            println!("VECTOR {}",json!(["compose",spec,result]));
        }
        for (k,v) in [("opacity","0.5"),("opacity","bad"),("scale","1 2"),("scale","1"),("scale","?"),("r","5"),("fill","red"),("color","accent"),("border-color","blue"),("backgroundColor","blue"),("height","20"),("no-such","3"),("animation-timing-function","ease"),("stroke-dashoffset","3"),("box-shadow","none"),("font-weight","700"),("color","-exact-tint"),("fill","-exact-labl"),("border-color","secondary-label"),("box-shadow","0 0 2px -exact-tint"),("opacity","secondary-label"),("stroke","1px"),("translate","-exact-tint")]{
            let span=Span::default();
            let mut file=File::default();
            file.keyframes.push(KeyframesDecl{name:"demo".into(),span,frames:vec![KeyframeDecl{selectors:vec![0.,100.],attrs:vec![input(0,k,v)],span}]});
            let errors=l.declare_keyframes(&file).into_iter().map(|e|(e.id,e.message)).collect::<Vec<_>>();
            let mask=l.keyframes.remove("demo").map(|props|props.iter().fold(0u32,|a,&p|a|(1<<(p as u32))));
            println!("VECTOR {}",json!(["frame",k,v,errors,mask]));
        }
        for css in ["","0%{opacity:1;}","0%,100%{fill:red;}","0%{scale:1;}100%{scale:2;}","0%{opacity:bad;}","0%{r:4;}","0%{rotate:30deg;}","101%{opacity:1;}","0%{scale:bad;}","0%{box-shadow:none;}","0%{color:red;}100%{color:blue;}"]{
            let r=match Keyframes::parse(css){
                Ok(rule)=>json!([rule.properties().iter().fold(0u32,|m,&p|m|(1<<(p as u32))),rule.css()]),
                Err(e)=>json!([2147483648u32,format!("`keyframes demo`: {e}")]),
            };
            println!("VECTOR {}",json!(["rule",css,r]));
        }
        l.keyframes=prior;
    })
}

#[test]
fn choices() {
    let span = Span::at(1, 2, 3, 0);
    let dynamic = || Expr::Ident("v".into(), span);
    let word = |s: &str| Expr::Str(s.into(), span);
    let bind = |v: Expr, b: Expr| Expr::Let {
        name: "v".into(),
        value: Box::new(v),
        body: Box::new(b),
        span,
    };
    let choice =
        |yes: Expr, no: Expr| Expr::Ternary(Box::new(dynamic()), Box::new(yes), Box::new(no), span);
    for s in [
        "1",
        "3px",
        "1em",
        "2vh",
        "left",
        "calc(3px)",
        "x",
        "e",
        "1.4",
    ] {
        for value in [
            word(s),
            choice(word("1px"), word(s)),
            bind(word(s), dynamic()),
            bind(word(s), bind(dynamic(), dynamic())),
            Expr::Template(
                vec![TemplatePart::Expr(dynamic()), TemplatePart::Text(s.into())],
                span,
            ),
            Expr::Template(
                vec![
                    TemplatePart::Text("2".into()),
                    TemplatePart::Expr(choice(word(""), word(s))),
                    TemplatePart::Text("px".into()),
                ],
                span,
            ),
            Expr::Binary(BinOp::Add, Box::new(dynamic()), Box::new(word(s)), span),
            Expr::Binary(BinOp::Add, Box::new(word("2")), Box::new(word(s)), span),
            // A bound choice and a choice inside a sum are explored, not unknown.
            bind(choice(word("1px"), word(s)), dynamic()),
            Expr::Binary(BinOp::Add, Box::new(word("2")), Box::new(choice(word("px"), word(s))), span),
            Expr::Binary(BinOp::Add, Box::new(choice(word("1"), word(s))), Box::new(word("px")), span),
        ] {
            for length in [false, true] {
                let mut g = Choices::default();
                g.visit(&value, length);
                let mut texts = vec![];
                let err = if length {
                    check_length("refX", &value).err().map(|e| e.message)
                } else {
                    each_literal(&value, &mut |t, _| {
                        texts.push(t.to_owned());
                        Ok(())
                    })
                    .unwrap();
                    None
                };
                println!(
                    "VECTOR {}",
                    json!(["choice", length, g.text, g.rows, texts, err])
                );
            }
        }
    }
    let typed = |e: Expr| {
        Expr::Typed(
            Box::new(e),
            contract_syntax::TypeExpr::Named("T".into(), span),
            span,
        )
    };
    for (levels, wraps) in [(9, 0), (10, 0), (10, 1), (10, 2), (10, 3), (10, 4)] {
        let mut value = dynamic();
        for _ in 0..levels {
            value = bind(choice(dynamic(), dynamic()), value);
        }
        value = bind(choice(word("a"), word("b")), value);
        for _ in 0..wraps {
            value = typed(value);
        }
        let mut g = Choices::default();
        g.visit(&value, false);
        let mut count = 0u32;
        each_literal(&value, &mut |_, _| {
            count += 1;
            Ok(())
        })
        .unwrap();
        println!("VECTOR {}", json!(["budget", g.text, g.rows, count]));
    }
    for (parts, wraps) in [
        (2, 1),
        (1362, 0),
        (1363, 0),
        (1363, 1),
        (1363, 2),
        (1364, 0),
        (1364, 1),
        (1364, 2),
        (1365, 0),
    ] {
        let mut value = Expr::Template(
            (0..parts)
                .map(|i| TemplatePart::Expr(word(if i == 0 { "x" } else { "" })))
                .collect(),
            span,
        );
        for _ in 0..wraps {
            value = typed(value);
        }
        let mut g = Choices::default();
        g.visit(&value, true);
        let err = check_length("refX", &value).err().map(|e| e.message);
        println!("VECTOR {}", json!(["budget-length", g.text, g.rows, err]));
    }
    // Deep trees on this test thread's default 2 MiB stack: the syntax caps
    // one expression at 100 levels, and derive expansion nests them further.
    // Rust's walks stop at 4,096 visits; the projection reaches every node.
    // Rust's own walks overflow this stack below 1,000 nested lets and
    // below 4,097 nested choices. Keep each shape to depths Rust answers.
    for (depth, shapes) in [(100usize, 0..3), (400, 0..3), (1000, 0..1)] {
        for shape in shapes {
            let mut value = word("1em");
            for i in 0..depth {
                value = match shape {
                    0 => choice(word(if i % 2 == 0 { "2px" } else { "x" }), value),
                    1 => bind(word("3px"), value),
                    _ => Expr::Typed(
                        Box::new(value),
                        contract_syntax::TypeExpr::Named("T".into(), span),
                        span,
                    ),
                };
            }
            let mut count = 0u32;
            each_literal(&value, &mut |_, _| {
                count += 1;
                Ok(())
            })
            .unwrap();
            let err = check_length("refX", &value).err().map(|e| e.message);
            println!("VECTOR {}", json!(["deep", depth, shape, count, err]));
            // Drop the chain without recursion.
            let mut rest = Some(value);
            while let Some(e) = rest.take() {
                rest = match e {
                    Expr::Ternary(_, _, no, _) => Some(*no),
                    Expr::Let { body, .. } => Some(*body),
                    Expr::Typed(inner, ..) => Some(*inner),
                    _ => None,
                };
            }
        }
    }
}
