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
    use projection::*;
    let mut cx=crate::cx::LowerCx::default();
    for (tag,ext) in [("a-b","local/q"),("n-m","abc"),("one-more","abc"),("text","local/a")] {
        let view=DeclaredView{extension:ext.into(),props:[("size".into(),"bool".into()),("center".into(),"string".into())].into(),events:[("drag".into(),vec!["number".into()])].into(),..Default::default()};
        cx.declared_views.insert(tag.into(),view);
    }
    let (mut data,rows)=views(&cx);
    for tag in ["a-b","n-m","other"] {
        let index=crate::native_typed::declared(&cx,tag).map(|view|cx.declared_views.keys().position(|k|k==tag && cx.declared_views[k]==view).unwrap() as u32).unwrap_or(u32::MAX);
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
    for (n,args) in [("",vec![]),("missing",vec![]),("ok",vec![]),("long",vec!["number","bool"]),("wrong",vec!["number"]),("unknown",vec!["handle<a>"]),("ok",vec!["number","bool"]),("zero",vec![])] {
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
