fn fixtures(){
    let s=Span::at(2,3,4,5);
    let id=|name:&str|Expr::Ident(name.into(),s);
    let attr=|name:&str,v:Expr|Attr{name:name.into(),value:v,span:s,written:true};
    let mut file=parse(include_str!("device.txt")).unwrap();
    let outlet=Node::Element{tag:"outlet".into(),positional:vec![],attrs:vec![],children:vec![],span:s,instance:42};
    let use_node=|name:&str,children:Vec<Node>|Node::Use{name:name.into(),args:vec![],children,span:s};
    let fill=Node::Children{span:s};
    let slot=Node::Slot{name:Some("side".into()),span:s};
    let section=Node::Section{name:"side".into(),attrs:vec![],when:None,body:vec![fill.clone()],span:s};
    let arms=vec![
        ViewMatchArm{pattern:MatchPattern::Variant{qualifier:Some("M".into()),variant:"Yes".into(),bindings:vec!["x".into(),"y".into()]},body:vec![slot.clone()],span:s},
        ViewMatchArm{pattern:MatchPattern::Wildcard,body:vec![outlet.clone()],span:Span::point(3,4)}];
    let views=vec![
        Node::MatchArms{tag:1,subject:id("mode"),outcome:None,arms:arms.clone(),span:s},
        Node::When{tag:0,cond:id("x"),then:vec![outlet.clone()],otherwise:vec![fill.clone()],span:s},
        Node::Match{tag:0,subject:id("opt"),some:("x".into(),vec![outlet.clone()]),none:vec![outlet.clone()],span:s},
        Node::Let{name:"n".into(),value:id("a"),body:vec![outlet.clone()],span:s},
        Node::WithStyle{attrs:vec![],body:vec![outlet.clone()],span:s},
        Node::Each{tag:1,var:"e".into(),index:None,list:id("l"),key:id("k"),body:vec![outlet.clone()],span:s},
        section.clone(),use_node("Child",vec![outlet.clone()])];
    crate::views(&file,&views);
    for arm in 0..2 {
        let mut d=Doc::new();
        let args=[d.put(&id("m")),0,d.put(&s)];
        let x=d.row(1,0,&args);
        let y=d.put(&arms);
        check(15,d,x,y,arm,arm_gate(&id("m"),None,&arms,arm as usize,s));
    }
    for node in &views {
        let list=vec![node.clone()];
        one(11,&list,mounts(&list));
    }
    for c in &mut file.components{c.slot=true;}
    file.components[0].view=vec![use_node("Child",vec![fill.clone()])];
    file.components[1].view=vec![use_node("App",vec![slot.clone()])];
    for j in 0..3{
        if j==1 {file.components[1].view.push(fill.clone())}
        if j==2 {file.components[1].slot=false}
        let gone=discarded_slots(&file);
        one(9,&file,Vec::from_iter(gone.clone()));
        let index=file.components.iter().enumerate().map(|(i,c)|(c.name.as_str(),i)).collect();
        for (nodes,depth) in [(&views,0),(&file.components[0].view,256),(&views,256),(&file.components[1].view,255)]{
            let mut d=Doc::new();
            let x=d.put(nodes);
            let args=[d.put(&file),d.list(&Vec::from_iter(gone.clone()))];
            let y=d.row(1,0,&args);
            let result=needs_rename(nodes,&file,&index,&gone,depth).map_or(2,u32::from);
            check(10,d,x,y,depth as u64,result);
        }
    }
    for v in [id("a"),Expr::Typed(Box::new(Expr::List(vec![],s)),TypeExpr::Infer(s),s),Expr::Number(0.,s),Expr::Bool(false,s),Expr::None(s),Expr::Str("".into(),s)]{
        one(12,&v,computed(&v));
    }
    let mut route_file=parse("routes nav:\n  home \"/\" Child\ncomponent App:\n  view:\n    outlet\ncomponent Child:\n  view:\n    text \"ok\"\n").unwrap();
    root_cases(&route_file);
    let root_resource=file.components[1].resources[0].clone();
    route_file.components[0].resources.push(root_resource);
    for (index,(name,ty)) in [("x","number"),("ok","bool"),("name","string"),("price","number"),("url","string"),("entry","entry"),("visitId","string"),("unused","string")].iter().enumerate(){
        route_file.components[1].props.push(Param{name:name.to_string(),ty:Some(TypeExpr::Named(ty.to_string(),s)),span:s});
    }
    let rows=route_file.routes.as_mut().unwrap();
    let row=&mut rows.rows[0];
    row.pattern="/:x/punused/:nameSuffix".into();
    row.path_params.push(RoutePathParamDecl{name:"x".into(),kind:RouteParamKindAst::SafeUint,span:s});
    for (key,kind,value) in [("ok",RouteParamKindAst::Bool,"true"),("name",RouteParamKindAst::Text,"Mö"),("price",RouteParamKindAst::SafeInt,"-42.25")]{
        row.query_params.push(RouteQueryParamDecl{name:key.into(),kind,default_value:Some(value.into()),identity:false,span:s});
    }
    let mut simple=route_file.clone();
    simple.components[1].props.clear();
    for mode in 0..6{
        let mut f=if mode<2{simple.clone()}else{route_file.clone()};
        let r=f.routes.as_mut().unwrap();
        let row=&mut r.rows[0];
        if mode>=3{
            row.split=true;
            row.tab=mode>=4;
            row.fields=vec![attr("empty",id("Empty")),attr("pending",id("HomePending"))];
            row.guard=Some(RouteGuardDecl{condition:id("vp"),redirect_to:"login".into(),span:s});
            r.fields.push(attr("pending",id("Pending")));
        }
        if mode==5{r.fields.push(attr("shell",id("Shell")));}
        if mode==2{row.query_params[0].default_value=None;}
        let mut d=Doc::new();
        let x=d.put(&f);
        let view=match mode{0=>views.clone(),1=>vec![fill.clone()],_=>vec![outlet.clone()]};
        let y=d.put(&view);
        check(17,d,x,y,0,routes::expand_outlets(&f,&view));
        one(7,&f,routes::has_settled_route_guards(&f));
        let routes=f.routes.as_ref().unwrap();
        let mut d=Doc::new();
        let x=d.put(&f);
        let args=[d.put(routes),d.text("home")];
        let y=d.row(1,0,&args);
        let z=d.put(&s);
        check(19,d,x,y,z,reference::route_visits_expr(&f,routes,"home",s));
    }
    for entry in ["@e","@e#view1","@ex","@t",""]{
        let key=Expr::Member(Box::new(id(entry)),"name".into(),s);
        let rhs=Expr::Str("home".into(),s);
        let a=Expr::Binary(BinOp::Eq,Box::new(key.clone()),Box::new(rhs.clone()),s);
        let b=Expr::Binary(BinOp::Eq,Box::new(rhs),Box::new(key),s);
        let held=Expr::Unary(UnOp::Not,Box::new(id("@route_hold")),s);
        let guarded=Expr::Binary(BinOp::And,Box::new(a.clone()),Box::new(held),s);
        for test in [a,b,guarded,id(entry)]{one(18,&test,reference::route_arm_match(&test));}
    }
    let mut d=Doc::new();
    let args=[d.put(&id("visits")),d.text("r#1")];
    let x=d.row(1,0,&args);
    let args=[d.put(&id("v")),d.put(&Expr::None(s))];
    let y=d.row(1,0,&args);
    let z=d.put(&s);
    check(20,d,x,y,z,reference::route_resource_lookup_expr(&id("visits"),"r#1",id("v"),Expr::None(s),s));
    let ty=|name:&str|TypeExpr::Named(name.into(),s);
    file.shapes.push(ShapeDecl{name:"Recursive".into(),fields:vec![Field{name:"selfRef".into(),ty:ty("Recursive"),span:s}],span:s});
    let placeholder=Placeholder{source:"empty".into(),args:vec![Expr::NamedArg("width".into(),Box::new(id("width")),s)],span:s};
    for t in [ty("VP"),ty("Recursive"),ty("number"),ty("bool"),ty("string"),ty("no"),TypeExpr::Infer(s),TypeExpr::Enum(vec!["blue".into()],s), TypeExpr::Option(Box::new(ty("VP")),s),TypeExpr::List(Box::new(ty("VP")),s),TypeExpr::Id("T".into(),IdCarrier::Number,s),TypeExpr::Id("U".into(),IdCarrier::String,s)]{
        let mut d=Doc::new();
        let args=[d.put(&t),d.put(&placeholder)];
        let x=d.row(1,0,&args);
        let y=d.put(&file);
        let z=d.put(&s);
        check(21,d,x,y,z,reference::zero_expr_for_type(&t,Some(&placeholder),&file,s));
    }
}
