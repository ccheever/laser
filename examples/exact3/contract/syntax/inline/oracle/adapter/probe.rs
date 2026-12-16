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
