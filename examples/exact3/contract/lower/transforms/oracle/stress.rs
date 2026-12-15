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
    let string_ty=crate::native_typed::wire::ty_bytes(&Ty::String);
    for i in 0..1_000_000 {
        let mut bytes=match next(4){0=>b"a-".to_vec(),1=>b"x-xx".to_vec(),_=>vec![]};
        for _ in 0..next(20) {bytes.push(alphabet[next(alphabet.len())]);}
        if i%4==0{bytes.push(u8::try_from((i/4)%256).unwrap());}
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
        let admitted=reference::fits(&d,&Ty::String)||reference::names_case(&d,a);
        let step=cl_native_prop_step(d.as_bytes(),&string_ty,a.as_bytes(),true,true,false,false).unwrap();
        assert_eq!(step,u32::from(!admitted),"prop {i} {d:?} {a:?}");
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
        generated_chrome(i as usize, next(1<<24), span);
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

#[test]
fn adapter_boundaries() {
    let max = u32::MAX as usize;
    for (offset, len) in [(0,0), (0,max-4), (0,max-3), (max-4,0), (max-4,1),
                          (max,0), (max+1,0), (0,max+1), (usize::MAX,usize::MAX)] {
        let expected = (offset as u128 + len as u128 + 4 <= u128::from(u32::MAX))
            .then(|| (u32::try_from(offset).unwrap(), u32::try_from(len).unwrap()));
        assert_eq!(crate::projection::entry_size(offset,len),expected);
    }
    let styles = ["plain", "café", "café"];
    let mut pool = vec![];
    let ids: Vec<_> = styles.iter().map(|s| crate::projection::add(&mut pool,s.as_bytes())).collect();
    for name in ["plain","café","cafe"] {
        let index = styles.iter().position(|&s|s==name).map_or(u32::MAX,|i|u32::try_from(i).unwrap());
        assert_eq!(cl_swipe_rows_inputs(&pool,&ids,name.as_bytes(),2).unwrap(),index);
    }
    for decl in ["string", "number", "enum<red|blue>"] {
        let ty = Ty::String;
        let wire = crate::native_typed::wire::ty_bytes(&ty);
        for literal in ["red","other"] {
            let admitted = reference::fits(decl,&ty) || reference::names_case(decl,literal);
            let step = cl_native_prop_step(decl.as_bytes(),&wire,literal.as_bytes(),true,true,false,false).unwrap();
            assert_eq!(step,u32::from(!admitted),"{decl} {literal}");
        }
    }
    let mut file=contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let checked=contract_types::check(&file,crate::is_module_tag).unwrap();
    let root=&checked.types.components[0];
    let mut probe=root.clone();
    for host in include!("hosts.rs") {
        for name in [host.to_string(), format!("{host}x"), host[..host.len()-1].to_owned()] {
            probe.sources.clear();
            probe.sources.insert(name.clone(),(vec![],Ty::String));
            let expected=reference::names_tokens_outside_views(&file,&probe);
            assert_eq!(expected,!exact_plan::host_owned_source(&name));
            assert_eq!(crate::native::names_tokens_outside_views(&file,&probe),expected,"host {name}");
        }
    }
    assert_eq!(format!("{:?}",crate::a11y_merge::component_template(&file.components[0])),
               format!("{:?}",reference_a11y::component_template(&file.components[0])));
    assert_eq!(crate::native::names_tokens_outside_views(&file,root),reference::names_tokens_outside_views(&file,root));
    let span=Span::default();
    let n=Node::Element{tag:"a-b".into(),positional:vec![],attrs:vec![Attr{name:"unknown".into(),
        value:Expr::Bool(true,span),span,written:true}],children:vec![],instance:1,span};
    for id in ["lower-attr-tag","lower-unknown-attr","lower-native-prop"] {
        let err=||crate::LowerError{id,message:"why".into(),span};
        assert_eq!(crate::native::name_the_fix(&n,err()).message,reference::name_the_fix(&n,err()).message);
    }
    file.components[0].view.push(n);
    assert_eq!(crate::native::names_tokens_outside_views(&file,root),reference::names_tokens_outside_views(&file,root));
    let mut data=vec![];
    let expr=Expr::Member(Box::new(Expr::Ident("nav".into(),span)),"stack".into(),span);
    let mut rows=vec![];
    crate::chrome::chrome_input::expression(&mut data,&expr,&mut rows);
    assert_eq!(cl_chrome_loop(&data,&rows,b"nav").unwrap()==1,crate::routes::is_stack_list(&expr,"nav"));
}

fn generated_chrome(i: usize, bits: usize, span: Span) {
    use crate::chrome::chrome_input::{expression,overflow_input};
    let names = ["overflow","overflowX","overflow-y","overflow-x","overflowY","other"];
    let tokens = ["", " ", "unset", "visible", "clip", "hidden", "auto", "scroll",
        "hidden visible", "clip visible", "x( a ) hidden", "\u{2002}unset", "( ", "a\u{c}clip", ")", "🦀"];
    let lit=|v:usize| Expr::Str(tokens[v%tokens.len()].into(),span);
    let id=|name:&str| Expr::Ident(name.into(),span);
    let mut attrs=vec![];
    for j in 0..bits%4+1 {
        let v=bits.rotate_right(u32::try_from(j*7).unwrap());
        let value=match v%7 {
            0=>Expr::None(span),
            1=>id("d"),
            2=>Expr::Ternary(Box::new(id("flag")),Box::new(lit(v>>5)),Box::new(lit(v>>9)),span),
            3=>Expr::Let{name:"k".into(),value:Box::new(lit(v>>7)),body:Box::new(lit(v>>12)),span},
            _=>lit(v>>10),
        };
        attrs.push(Attr{name:names[(v>>3)%names.len()].into(),value,span,written:true});
    }
    let mut data=vec![];
    let input=overflow_input(&mut data,&attrs);
    let expected=crate::overflow::Overflow::of(&attrs,"scroll").scrolls_y()!=Some(false);
    assert_eq!(cl_chrome_vertical(&data,&input).unwrap(),u32::from(expected),"axes {i} {attrs:?}");
    let slot=if bits&16==0 {"nav"} else {"other"};
    let field=["stack","tabs","name","stacks"][bits>>6&3];
    let list=if bits&8==0 {Expr::Member(Box::new(id(slot)),field.into(),span)}
        else {Expr::Call(field.into(),vec![id(slot);bits>>4&3],span)};
    let mut rows=vec![];
    expression(&mut data,&list,&mut rows);
    let kind=if crate::routes::is_stack_list(&list,"nav") {1}
        else if matches!(&list,Expr::Member(_,field,_) if field=="tabs" && slot=="nav") {2} else {0};
    assert_eq!(cl_chrome_loop(&data,&rows,b"nav").unwrap(),kind,"loop {i} {list:?}");
    let pair=(Box::new(list),Box::new(lit(bits>>14)));
    let (a,b)=if bits&1==0 {pair} else {(pair.1,pair.0)};
    let cond=Expr::Binary(contract_syntax::BinOp::Eq,a,b,span);
    let want=crate::routes::route_arm_match(&cond);
    rows.clear();
    expression(&mut data,&cond,&mut rows);
    let found=cl_chrome_route_arm(&data,&rows).unwrap();
    let got=(found!=u32::MAX).then(||crate::projection::text(&data,found));
    assert_eq!(got,want.as_deref(),"condition {i} {cond:?}");
}
