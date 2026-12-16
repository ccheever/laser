// Identical calls run against the pinned crate and the installed adapter.
// This probe runs separately from the crate's unchanged tests.
fn entry_probe()->String {
    use std::fmt::Write;
    let mut output=String::new();
    macro_rules! record { ($v:expr)=>{writeln!(output,"{:?}",$v).unwrap()} }
    let f=parse(include_str!(concat!(env!("group"),"/oracle/device.txt"))).unwrap();
    let c=&f.components[1];
    let r=&c.resources[0];
    let s=Span::point(1,1);
    let id=|name:&str|Expr::Ident(name.to_string(),s);
    record!(inline::lifted("a",u32::MAX));
    record!(inline::hoisted("c","a"));
    record!(inline::device_fact(r));
    record!(inline::reads_device(r));
    record!(r.request_reads());
    record!(inline::attribute_values(&Attr{name:"x".into(),value:id("a"),span:s,written:true}));
    let stmt=Stmt::Command{name:"save".into(),args:vec![],span:s};
    record!(inline::commands(&[stmt.clone()],"save"));
    record!(with_captures(vec![stmt.clone()],&[("name".into(),s)]));
    record!(call_marked(vec![stmt],&BTreeMap::from([("save".into(),("target".into(),vec![id("x")],s))])));
    record!(is_action(&TypeExpr::Action(None,s)));
    record!(untyped_leaf(&Expr::None(s)));
    record!(computed(&Expr::Call("foo".into(),vec![],s)));
    record!(expr_mentions_free(&id("foo"),&BTreeSet::from(["foo"])));
    record!(clock_readers(&f).len());
    let gone=discarded_slots(&f);
    record!(&gone);
    let index=f.components.iter().enumerate().map(|(i,c)|(c.name.as_str(),i)).collect();
    record!(needs_rename(&c.view,&f,&index,&gone,256));
    record!(split_slot_children(&c.view));
    let mut found=BTreeSet::new();
    routes::collect_expr_idents(&id("z"),&mut BTreeSet::new(),&mut found);
    record!(found);
    let route=parse("routes nav:\n  home \"/\" Child\ncomponent App:\n  view:\n    outlet\ncomponent Child:\n  view:\n    text \"ok\"\n").unwrap();
    record!(routes::guard_root_resources(&route,&id("flag")));
    record!(routes::has_settled_route_guards(&route));
    let cond=Expr::Binary(BinOp::Eq,Box::new(Expr::Member(Box::new(id("@e")),"name".into(),s)),Box::new(Expr::Str("home".into(),s)),s);
    record!(reference::route_arm_match(&cond));
    let visits=reference::route_visits_expr(&route,route.routes.as_ref().unwrap(),"home",s);
    record!(&visits);
    record!(reference::route_resource_lookup_expr(&visits,"lifted",id("i"),Expr::None(s),s));
    record!(reference::zero_expr_for_type(&TypeExpr::Named("number".into(),s),None,&f,s));
    record!(names(c,2));
    let (ex,errors)=inline::expand_checked(&f,true);
    record!(errors);
    record!(early_states(&ex.root,&ex.owners,&ex.owned,&mut Vec::new()));
    record!(ex.component_actions().map(|(i,n)|(&i.component,n)).collect::<Vec<_>>());
    record!(ex);
    // A retained use with a none argument needs the final body pass
    // even when there is no ordinary use to expand in its parent.
    let (nested,compiled)=retained_use(&f);
    let (_,components,errors)=inline::expand_selective(&nested,&compiled,true);
    record!(errors);
    record!(&components[1].view);
    for value in [Expr::Bool(false,s),Expr::Ident("deliver".into(),s),Expr::Call("deliver".into(),vec![],s)]{
        let (f,_)=callback_input(value);
        let (ex,errors)=inline::expand_checked(&f,true);
        record!(errors);
        record!(ex.root.actions);
    }
    output
}

fn retained_use(f:&File)->(File,BTreeSet<String>){
    let s=Span::point(1,1);
    let c=&f.components[1];
    let mut nested=f.clone();
    let mut leaf=c.clone();
    leaf.name="Leaf".into();
    nested.components.push(leaf);
    nested.components[1].view=vec![Node::Use{name:"Leaf".into(),args:vec![
        Attr{name:"active".into(),value:Expr::None(s),span:s,written:true}
    ],children:vec![],span:s}];
    let compiled=BTreeSet::from(["Child".into(),"Leaf".into()]);
    (nested,compiled)
}

fn callback_input(value:Expr)->(File,Node){
    let s=Span::point(5,8);
    let mut f=parse(include_str!(concat!(env!("group"),"/oracle/device.txt"))).unwrap();
    let callback="onComplete";
    let action=|name:&str,body|Action{name:name.into(),params:vec![],requires:vec![],body,span:s};
    f.components[0].actions.push(action("deliver",vec![]));
    let c=&mut f.components[1];
    c.view.clear();
    c.resources.clear();
    c.props=vec![Param{name:callback.into(),ty:Some(TypeExpr::Action(None,s)),span:s}];
    c.actions.push(action("notify",vec![Stmt::Command{name:callback.into(),args:vec![],span:s}]));
    let attr=Attr{name:callback.into(),value:value.clone(),span:s,written:true};
    let n=Node::Use{name:c.name.clone(),args:vec![attr],children:vec![],span:s};
    f.components[0].view=vec![n.clone()];
    (f,n)
}

fn site_probe()->String{
    use std::fmt::Write;
    std::thread::Builder::new().stack_size(32*1024*1024).spawn(||{
        let mut result=String::new();
        let span=Span::point(7,6);
        let site=|children|Node::Element{tag:"column".into(),positional:vec![],attrs:vec![],children,instance:0,span};
        for via_use in [false,true]{
            for depth in [255,256]{
                let mut file=parse(include_str!(concat!(env!("group"),"/oracle/device.txt"))).unwrap();
                let c=&mut file.components[1];
                c.props.clear();
                c.resources.clear();
                c.view=vec![site(vec![])];
                let mut inner=if via_use{Node::Use{name:c.name.clone(),args:vec![],children:vec![],span}}else{site(vec![])};
                for _ in 0..depth{inner=site(vec![inner]);}
                file.components[0].view=vec![inner];
                let (ex,errors)=inline::expand_checked(&file,true);
                assert_eq!(errors.is_empty(),depth==255);
                writeln!(result,"{errors:?} {:?}",ex.root.view).unwrap();
            }
        }
        result
    }).unwrap().join().unwrap()
}
