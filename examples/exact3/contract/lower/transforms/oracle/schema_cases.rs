#[path="schema.rs"]
mod schema;

fn words(b:&[u32])->String {
    hex(&b.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

fn schema_cases(v:&mut String) {
    use crate::*;
    use contract_types::Ty;
    let file=contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let mut checked=contract_types::check(&file,crate::is_module_tag).unwrap();
    let shapes=&mut checked.types.shapes.map;
    let rec=|s:&str| Ty::Record(s.into());
    shapes.insert("Empty".into(),vec![]);
    shapes.insert("Pt".into(),vec![("x".into(),Ty::Number),("y\n\"".into(),Ty::Option(Box::new(Ty::String)))]);
    shapes.insert("Cycle".into(),vec![("next".into(),rec("Cycle"))]);
    shapes.insert("Bad".into(),vec![("void".into(),Ty::Unit)]);
    let file=&file;
    let ex=&checked.expanded;
    let root=&ex.root;
    let shared:Vec<contract_syntax::Expr>=vec![];
    let l=include!("lowerer.rs");
    for (depth,t) in [
        (0,rec("Pt")),(0,Ty::List(Box::new(rec("Pt")))),(0,rec("Cycle")),
        (16,rec("Empty")),(15,rec("Pt")),(14,rec("Pt")),(0,rec("Bad")),
        (0,rec("Missing")),(0,Ty::TaggedEnum("No".into())),(0,Ty::Unknown),
        (16,Ty::Number),(17,Ty::Number),(16,Ty::Option(Box::new(Ty::Bool))),
        (15,Ty::BoundedList(Box::new(Ty::Enum(vec![])),3)),
    ] {
        let wire=schema::Schema::from(&t,&l.types.shapes);
        let answer=l.prop_schema(&t,depth).map(|s|s.to_string()).unwrap_or_default();
        writeln!(v,"schema\t{}\t{}\t{depth}\t{}",hex(&wire.data),words(&wire.nodes),hex(answer.as_bytes())).unwrap();
    }
}

#[path="projection.rs"]
mod projection;

fn view_cases(v:&mut String) {
    use crate::*;
    use contract_types::Ty;
    use contract_syntax::{Attr,Expr,Span,Node};
    use self::projection::*;
    let mut cx=crate::cx::LowerCx::default();
    for (tag,ext) in [("a-b","local/q"),("n-m","abc"),("one-more","abc"),("text","local/a")] {
        let view=DeclaredView{extension:ext.into(),props:[("size".into(),"bool".into()),("center".into(),"string".into())].into(),events:[("drag".into(),vec!["number".into()])].into(),..Default::default()};
        cx.declared_views.insert(tag.into(),view);
    }
    let (mut data,rows)=views(&cx);
    for tag in ["a-b","n-m","other"] {
        let index=crate::native_typed::declared(&cx,tag).map(|view|u32::try_from(cx.declared_views.keys().position(|k|k==tag && cx.declared_views[k]==view).unwrap()).unwrap()).unwrap_or(u32::MAX);
        for name in ["drag","size","center","missing"] {
            let yes=crate::native_typed::declares_prop(&cx,tag,name);
            writeln!(v,"prop\t{}\t{}\t{}\t{}\t{index}\t{yes}",hex(&data),words(&rows),hex(tag.as_bytes()),hex(name.as_bytes())).unwrap();
        }
    }
    let view=contract_syntax::parse("component App\n  view\n    a-b\n      n-m\n    text\n    one-more\n    a-b\n    other-tag\n").unwrap();
    let nodes=&view.components[0].view;
    let ids=tags(&mut data,Node::walk(nodes));
    let used=crate::native_typed::used_extensions(&cx,nodes);
    let ord:Vec<_>=used.iter().map(|s|rows.chunks(6).find(|r|text(&data,r[1])==s).unwrap()[1]).collect();
    let all=crate::native_typed::declarations(&cx);
    assert_eq!(all,cx.declared_views);
    writeln!(v,"used\t{}\t{}\t{}\t{}",hex(&data),words(&rows),words(&ids),words(&ord)).unwrap();
    let file=&contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let mut checked=contract_types::check(file,crate::is_module_tag).unwrap();
    checked.types.components[0].actions=vec![vec![Ty::Number],vec![Ty::Bool],vec![Ty::Unknown],vec![Ty::Number,Ty::Bool,Ty::String],vec![]];
    let ex=&checked.expanded;
    let root=&ex.root;
    let shared:Vec<contract_syntax::Expr>=vec![];
    let mut l=include!("lowerer.rs");
    l.actions=(0..5).map(exact_plan::ActionsId).collect();
    let names=["ok","wrong","unknown","long","zero"];
    for (i,&n) in names.iter().enumerate(){ l.action_names.insert(n,i); }
    for (n,args) in [("",vec![]),("missing",vec![]),("ok",vec![]),("long",vec!["number","bool"]),("wrong",vec!["number"]),("unknown",vec!["handle<a>"]),("ok",vec!["number","bool"]),("zero",vec![]),
        ("long",vec!["string"]),("long",vec!["string","number","bool"]),
        ("long",vec!["number","bool","string"]),("missing",vec!["number"])] {
        let args:Vec<String>=args.into_iter().map(String::from).collect();
        let sp=Span::default();
        let attr=Attr{name:"moveend".into(),value:if n.is_empty(){Expr::None(sp)}else{Expr::Ident(n.into(),sp)},span:sp,written:true};
        let mut data=vec![];
        let decl:Vec<_>=args.iter().map(|a|add(&mut data,a.as_bytes())).collect();
        let mut params=vec![];
        let mut action=u32::from(!n.is_empty());
        if let Some(&i)=l.action_names.get(n) {
            action=2;
            for ty in &l.types.components[0].actions[i] {
                params.extend([add(&mut data,&wire::ty_bytes(ty)),add(&mut data,ty.to_string().as_bytes())]);
            }
        }
        let mut handlers=vec![];
        let (code,msg)=match l.view_event("a-b",&args,&attr,&mut handlers) {
            Err(e)=>(match e.id {"lower-handler"=>1,"lower-unknown-action"=>2,"lower-handler-arity"=>3,"lower-handler-type"=>4,_=>panic!()},e.message),
            Ok(())=>{
                let marker=format!("{EVENT_MARKER}{}",attr.name);
                assert_eq!(handlers[0].2,vec![l.b.constant(&exact_plan::Value::str(&marker))]);
                (0,marker)
            }
        };
        writeln!(v,"event\t{}\t{}\t{}\t{}\t{action}\t{code}\t{}",hex(&data),words(&decl),words(&params),hex(n.as_bytes()),hex(msg.as_bytes())).unwrap();
    }
}

// Candidate ordinals are checked against the actual Plan body emitted by
// the reference builder. Values are distinct even for equal keys.
fn binding_cases(v:&mut String) {
    use crate::*;
    use contract_types::Scope;
    use contract_syntax::{Expr,Attr,Span};
    use exact_plan::asm::Asm;
    use self::projection::*;
    let file=&contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let checked=contract_types::check(file,crate::is_module_tag).unwrap();
    let ex=&checked.expanded;
    let root=&ex.root;
    let shared:Vec<contract_syntax::Expr>=vec![];
    let mut l=include!("lowerer.rs");
    let sp=Span::default();
    for (i,(keys,order)) in [
        ("",vec![]),("a",vec![0]),("aa",vec![1]),("ba",vec![1,0]),
        ("baa",vec![2,0]),("bab",vec![1,2]),("ba",vec![1,0]),
        ("b",vec![1,0]),("x",vec![]),("a",vec![]),("a",vec![]),
        // Undeclared beats missing, missing beats invalid default,
        // and a bad default still fails when the prop was supplied.
        ("x",vec![]),("a",vec![]),("b",vec![]),("a",vec![]),
    ].into_iter().enumerate(){
        let mut view=DeclaredView{extension:"local/p".into(),props:[("b".into(),"string".into()),("a".into(),"string".into())].into(),..Default::default()};
        if i==6||i==7{view.defaults.insert("a".into(),serde_json::json!("fallback"));}
        if matches!(i,9|11|12|14){view.required.push("b".into());}
        if (10..=13).contains(&i){view.defaults.insert("b".into(),serde_json::json!([]));}
        if i==14{view.defaults.insert("b".into(),serde_json::json!("fallback"));}
        l.cx.declared_views.insert("a-b".into(),view.clone());
        let (mut data,rows)=views(&l.cx);
        let mut input=vec![];
        let mut exprs=vec![];
        let mut pairs=vec![];
        for (j,key) in keys.chars().enumerate(){
            let name=key.to_string();
            let value=j.to_string();
            let written=i!=4;
            input.extend([add(&mut data,name.as_bytes()),written as u32]);
            pairs.push((name.clone(),value.clone()));
            exprs.push(Attr{name,value:Expr::Str(value,sp),span:sp,written});
        }
        let supplied=exprs.len();
        for (name,value) in &view.defaults{
            input.extend([add(&mut data,name.as_bytes()),if value.is_array(){4}else{1}]);
            pairs.push((name.clone(),value.as_str().unwrap_or("").into()));
        }
        let required:Vec<_>=view.required.iter().map(|n|add(&mut data,n.as_bytes())).collect();
        let mut bindings=vec![];
        let result=l.native_bindings("a-b",&exprs.iter().collect::<Vec<_>>(),&Scope::default(),0,&mut bindings,&mut vec![]);
        let (written,err)=match result {
            Ok(())=>{
                let mut asm=Asm::new();
                for &j in &order{
                    let (key,value)=&pairs[j as usize];
                    asm.str(l.b.str(key));
                    asm.str(l.b.str(value));
                }
                asm.native_props(u32::try_from(order.len()).unwrap());
                assert_eq!(l.b.code(asm),bindings[1].expr,"{keys}");
                (bindings[1].written as u32,String::new())
            }
            Err(e)=>(0,e.message),
        };
        writeln!(v,"bindings\t{}\t{}\t{}\t{}\t{supplied}\t{}\t{written}\t{}",hex(&data),words(&rows),words(&input),words(&required),words(&order),hex(err.as_bytes())).unwrap();
    }
    // The full Rust binding result distinguishes type refusal, publication
    // refusal, and success. Keep the compiler result as a separate input.
    let text = || Expr::Str("red".into(),sp);
    let list = || Expr::List(vec![text()],sp);
    for (decl,value) in [
        ("",text()), ("",list()), ("string",text()), ("number",text()),
        ("enum<red|blue>",text()), ("enum<green|blue>",text()),
        ("string[]",list()), ("number[]",list()),
        ("",Expr::Some(Box::new(text()),sp)),
        ("",Expr::Some(Box::new(list()),sp)),
    ] {
        l.cx.declared_views.remove("a-b");
        if !decl.is_empty() {
            let view=DeclaredView{props:[("a".into(),decl.into())].into(),..Default::default()};
            l.cx.declared_views.insert("a-b".into(),view);
        }
        let a=Attr{name:"a".into(),value,span:sp,written:true};
        let scope=Scope::default();
        let inferred=contract_types::infer(&a.value,&scope,&l.types.shapes).unwrap();
        let literal=match &a.value {Expr::Str(s,_)=>s.as_str(), _=>""};
        let mut bindings=vec![];
        let answer=l.native_bindings("a-b",&[&a],&scope,0,&mut bindings,&mut vec![]);
        let (code,message)=match answer {
            Ok(())=>{assert_eq!(bindings.len(),2);(0,"-".to_owned())},
            Err(e)=>{assert_eq!(e.span,sp); (match e.id {
                "contract-view-prop"=>1, "lower-native-prop"=>3, _=>panic!("{e:?}"),
            },hex(e.message.as_bytes()))}
        };
        let compiled=crate::expr::compile(&mut l,&mut Asm::new(),&a.value,&scope,&mut 0).unwrap();
        let schema=code==0 && !decl.is_empty() && matches!(a.value,Expr::List(..));
        writeln!(v,"admission\t{}\t{}\t{}\t{}\t{}\t{schema}\t{code}\t{message}",
            hex(decl.as_bytes()),hex(&wire::ty_bytes(&inferred)),hex(&wire::ty_bytes(&compiled)),
            hex(literal.as_bytes()),hex(inferred.to_string().as_bytes())).unwrap();
    }
}

fn partition_cases(v:&mut String) {
    use crate::{DeclaredView,native,cx::LowerCx};
    use contract_syntax::{Node,Attr,Expr,Span};
    use self::projection::*;
    let mut cx=LowerCx::default();
    for (tag,ext) in [("a-b","local/m"),("remote-x","pkg")] {
        cx.declared_views.insert(tag.into(),DeclaredView{
            extension:ext.into(),props:["center","size","data-key","class","gesture","width"].into_iter().map(|k|(k.into(),"string".into())).collect(),
            events:[("drag".into(),vec![])].into(),..Default::default()
        });
    }
    for tag in ["a-b","remote-x","unbound-x"] {
        for names in ["","id","id id","id size width drag","center size class","gesture data-key","width drag role"] {
            let (mut data,rows)=views(&cx);
            let mut props=vec![];
            let attrs=names.split_whitespace().enumerate().map(|(i,k)|{
                let span=Span::point(1,u32::try_from(i+1).unwrap());
                let literal=names!="id id"||i!=0;
                let value=if literal{Expr::Str("x".into(),span)}else{Expr::Ident("x".into(),span)};
                props.extend([add(&mut data,k.as_bytes()),literal as u32]);
                Attr{name:k.into(),value,written:true,span}
            }).collect::<Vec<_>>();
            let mut result=vec![];
            if let Some((p,r))=native::split_declared(&cx,tag,&attrs) {
                let mount=p.iter().find(|a|a.name=="@exact:id").map(|a|a.span.col-1).unwrap_or(u32::MAX);
                for a in p.iter().filter(|a|a.name!="@exact:id"){result.push(a.span.col-1);}
                result.insert(0,u32::try_from(result.len()+1).unwrap());
                result.extend(r.iter().rev().map(|a|a.span.col-1));
                result.push(mount);
            }
            writeln!(v,"split\t{}\t{}\t{}\t{}\t{}",hex(&data),words(&rows),hex(tag.as_bytes()),words(&props),words(&result)).unwrap();
        }
    }
    for view in ["text","a-b","a-b\n      n-m\n    a-b\n    row\n      a-b","row\n      remote-surface\n      exact-fixture"] {
        let file=contract_syntax::parse(&format!("component App\n  view\n    {view}\n")).unwrap();
        let nodes=&file.components[0].view;
        let mut data=vec![];
        let names=tags(&mut data,Node::walk(nodes));
        let out=native::module_tags(&file);
        assert_eq!(native::module_tags_in(nodes),out);
        let ord=out.iter().map(|(_,span)|u32::try_from(Node::walk(nodes).position(|n|n.span()==*span).unwrap()).unwrap()).collect::<Vec<_>>();
        writeln!(v,"tags\t{}\t{}\t{}",hex(&data),words(&names),words(&ord)).unwrap();
    }
}
