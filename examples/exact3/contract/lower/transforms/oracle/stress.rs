// The supplementary driver calls both the linked K and the original predicates.
// Compiled only after Cargo finishes the stock tests.
use contract_syntax::{Expr, Span, Node, Attr};
use contract_types::Ty;
use exact_plan::{builder::PlanBuilder,TypesId};
use cl_ffi::*;

#[test]
fn generated_transforms(){
    let mut x=0x9e3779b9u32;
    let mut next=|n:usize| {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        ((x>>8) as usize)%n
    };
    let span=Span::default();
    let target=Expr::Str("here".into(),span);
    let args=[Expr::Call("go".into(),vec![Expr::NamedArg("target".into(),Box::new(target.clone()),span)],span)];
    let view=[Node::Element{tag:"a-b".into(),positional:vec![],attrs:vec![Attr{name:"id".into(),value:target,span,written:true}],children:vec![],instance:1,span}];
    let mut data=vec![];
    let (call,fields,nodes,attrs)=crate::projection::command(&mut data,&view,&args);
    let mut scratch=[0;512];
    let mut buf=[0;512];
    let mut tag=[0;512];
    let alphabet=b"abcxyz-_-09AZ/\n ";
    let names=["","b","a","b|a","number","Σ","x","😀","false","\u{2002}a\t"];
    let mut count=0usize;
    for i in 0..1_000_000 {
        let mut bytes=match next(4){0=>b"a-".to_vec(),1=>b"x-xx".to_vec(),_=>vec![]};
        for _ in 0..next(20) {bytes.push(alphabet[next(alphabet.len())]);}
        if i%4==0{bytes.push((i/4) as u8);}
        let expected=std::str::from_utf8(&bytes).is_ok_and(reference::is_module_tag);
        assert_eq!(cl_is_module_tag(&bytes).unwrap(),expected,"tag {i} {bytes:?}");
        let a=names[next(names.len())];
        let b=names[next(names.len())];
        let mut d=match next(7){0=>"bool".into(),1=>"number".into(),2=>"string".into(),3=>"handle<".into(),_=>format!("enum<{a}| {b} >")};
        let mut t=match next(8){0=>Ty::Number,1=>Ty::Bool,2=>Ty::String,3=>Ty::Unknown,4=>Ty::Record(a.into()),_=>Ty::Enum(vec![b.into(),a.into()])};
        for _ in 0..next(6) {
            match next(6) {
                0=>{d=format!("option<{d}>");t=Ty::Option(Box::new(t));}
                1=>{d=format!("list<{d}>");t=Ty::List(Box::new(t));}
                2=>{d.push_str("[]");t=Ty::BoundedList(Box::new(t),2);}
                3=>d=format!("option<{d}>"),
                4=>d=format!("\u{2003}{d}\n"),
                _=>{d.pop();}
            }
        }
        let ty=crate::native_typed::wire::ty_bytes(&t);
        let got=(cl_native_typed_fits(d.as_bytes(),&ty).unwrap(),cl_native_typed_receives(&ty,d.as_bytes()).unwrap(),cl_native_typed_names_case(d.as_bytes(),a.as_bytes()).unwrap());
        let want=(reference::fits(&d,&t),reference::receives(&t,&d),reference::names_case(&d,a));
        assert_eq!(got,want,"decl {i} {d:?} {t:?} {a:?}");
        let value=match next(8){0=>"null",1=>"[]",2=>"false",3=>"32",4=>r#""a-\u0062""#,5=>r#""\udfff""#,6=>r#""\ud83c\udf1f""#,_=>r#""a-b""#};
        let mut extra=format!("{a:?}");
        for _ in 0..next(7){
            extra=if next(2)==0{format!("[{extra},0]")}else{format!(r#"{{"tag":{extra}}}"#)};
        }
        let mut json=format!("{{\n\"ignored\":{extra},\"viewCommand\":{{\"tag\":{value}}}}}");
        match next(8) {
            0=>{json.pop();}
            1=>json.push('!'),
            2=>json=json.replace("viewCommand","view\\u0043ommand"),
            3=>json=json.replace("\"viewCommand\":","\"viewCommand\":null,\"viewCommand\":"),
            4=>json=json.replace("\"tag\":","\"tag\":\"a-b\",\"tag\":"),
            _=>{}
        }
        let mut plan=PlanBuilder::new(exact_kernel_style::SCHEMA_DIGEST,0);
        let source=plan.source("go",&[],TypesId(0));
        plan.module(source,("iface","pkg"),"",true,false,"","",&json);
        let expected=reference::check_command(plan.plan(),&view,"go",&args,span).err().map(|e|e.message).unwrap_or_default();
        let size=cl_native_check_command(&data,json.as_bytes(),&fields,&nodes,&attrs,true,call,&mut scratch,&mut tag,&mut buf).unwrap();
        assert_eq!(buf.get(..size as usize),Some(expected.as_bytes()),"command {i} {json}");
        count+=1;
    }
    std::fs::write(std::env::var("TRANSFORM_STRESS").unwrap(),count.to_string()).unwrap();
}

#[path="reference_a11y.rs"]
mod reference_a11y;

// Exercise adapter entry points that the stock callers can bypass via
// another K operation. The reference functions are installed only here.
#[test]
fn direct_transforms() {
    use contract_syntax::TypeExpr;
    let span = Span::default();
    let mut cx = crate::cx::LowerCx::default();
    let mut view = crate::DeclaredView::default();
    for key in ["name", "data-id", "gesture", "class"] {
        view.props.insert(key.into(), "string".into());
    }
    cx.declared_views.insert("a-b".into(), view);
    for tag in ["a-b", "a-c", "missing-glyph", "button", "a-", "b-☀"] {
        assert_eq!(crate::native::tag(tag), reference::tag(tag));
        for key in ["name", "data-id", "gesture", "class", "unknown"] {
            let a = Attr { name: key.into(), value: Expr::Str("x".into(), span), span, written: true };
            assert_eq!(crate::native::declared(&cx, tag, &a), reference::declared(&cx, tag, &a));
        }
    }
    for value in [Expr::Str("name".into(), span), Expr::Ident("x".into(), span)] {
        let mut nodes = [Node::Element { tag: "text".into(), positional: vec![value.clone()],
            attrs: vec![], children: vec![], instance: 1, span }];
        let mut want = nodes.clone();
        crate::a11y_merge::mark_merged_view(&mut nodes, span).unwrap();
        reference_a11y::mark_merged_view(&mut want, span).unwrap();
        assert_eq!(format!("{nodes:?}"), format!("{want:?}"));
        let plain = TypeExpr::Named("string".into(), span);
        let cases = TypeExpr::Enum(vec!["name".into()], span);
        for keep in [false, true] {
            for ty in [plain.clone(), cases.clone()] {
                let inner = Expr::Typed(Box::new(value.clone()), plain.clone(), span);
                let mut actual = Expr::Typed(Box::new(inner), ty, span);
                let expected = reference::untyped(&actual, keep);
                crate::swipe_rows::test_erase(&mut actual, keep);
                assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
            }
        }
    }
}
