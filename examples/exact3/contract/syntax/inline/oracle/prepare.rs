fn preparation(file:&File){
    let s=Span::point(4,1);
    let id=|name:&str|Expr::Ident(name.into(),s);
    let node=|name:&str,args|Node::Use{name:name.into(),args,children:vec![],span:s};
    let attr=|name:&str,value|Attr{name:name.into(),value,span:s,written:true};
    let param=|name:&str,ty|Param{name:name.into(),ty:Some(ty),span:s};
    let mut f=file.clone();
    f.components[1].resources.clear();
    f.components[1].view.clear();
    f.components[1].props.push(param("callback",TypeExpr::Action(None,s)));
    one(32,&f.components[1],Vec::from_iter(value_names(&f.components[1])));
    f.components[1].props.pop();
    for name in ["absent","App","Child"]{
        let mut d=Doc::new();
        let x=d.put(&f);
        let y=d.text(name);
        let expected=f.components.iter().position(|c|c.name==name).map_or(0,|i|i as u32+1);
        check(53,d,x,y,0,expected);
    }
    for name in ["absent","App"]{
        let n=node(name,vec![]);
        f.components[0].view=vec![n.clone()];
        let (_,errors)=inline::expand_checked(&f,true);
        let mut d=Doc::new();
        let x=d.put(&n);
        let fields=[d.put(&f),d.list(&["App".to_string()]),0,d.row(1,0,&[]),0];
        let y=d.row(0,0,&fields);
        let z=d.row(1,0,&[]);
        check(50,d,x,y,z,errors);
    }
    for mode in 0..5{
        let c=&mut f.components[1];
        c.injects.clear();
        if mode==1 || mode==2{c.injects.push(param("data",TypeExpr::Infer(s)));}
        if mode==2{c.injects.push(param("other",TypeExpr::Infer(s)));}
        let arg=match mode{3=>Some(Expr::Call("next".into(),vec![],s)),4=>Some(Expr::None(s)),_=>None};
        let n=node("Child",arg.clone().map(|e|attr("active",e)).into_iter().collect());
        f.components[0].view=vec![n.clone()];
        let (ex,errors)=inline::expand_checked(&f,true);
        expansion_case(ex.clone());
        for op in [54,55]{
            let mut d=Doc::new();
            let file=d.put(&f);
            let x=d.at(d.at(file,26),1);
            let y=d.put(&n);
            let vals=[d.at(d.at(x,1),0),0,d.put(&arg)];
            let job=d.row(0,0,&vals);
            let jobs=d.row(1,0,&[job]);
            let empty=d.row(1,0,&[]);
            let errs=d.row(1,0,&[]);
            let z=d.row(0,0,&[jobs,empty,0,errs,0,empty,1,0,1,file,empty]);
            if op==54 {check(op,d,x,y,z,errors.clone());}
            else{check(op,d,x,y,z,ex.thunks.clone());}
        }
    }
    let fields=vec![id("a"),Expr::NamedArg("k".into(),Box::new(id("b")),s)];
    for key in ["dataTransfer","surface"]{
        let a=attr(key,Expr::Call("head".into(),fields.clone(),s));
        let mut projected=Vec::new();
        map_attr_value(&a,|e|{projected.push(e.clone());e.clone()});
        let elem=Node::Element{tag:"text".into(),positional:vec![],attrs:vec![a],children:vec![],instance:0,span:s};
        one(51,&elem,projected);
    }
    let when=id("condition");
    let section=Node::Section{name:"body".into(),attrs:vec![],when:Some(when.clone()),body:vec![],span:s};
    one(51,&section,vec![when]);
    f.components[1].injects.clear();
    f.components[1].props.clear();
    f.components[1].actions.push(Action{name:"done".into(),params:vec![],requires:vec![],body:vec![],span:s});
    f.components[1].mutations.push(MutationDecl{name:"save".into(),shape:TypeExpr::Infer(s),mode:MutationMode::Newest,refreshes:vec![],then:Some(("done".into(),s)),span:s});
    f.components[0].view=vec![node("Child",vec![])];
    let (expanded,errors)=inline::expand_checked(&f,true);
    assert!(errors.is_empty(),"{errors:?}");
    let mut d=Doc::new();
    let mut ex=expanded.clone();
    ex.body_instances.insert("Child".into(),ex.instances.clone());
    staged_case(ex.clone());
    expansion_case(ex);
    let x=d.put(&expanded);
    let expected:Vec<(String,String)>=expanded.component_actions().map(|(i,n)|(i.component.clone(),n.to_owned())).collect();
    check(52,d,x,0,0,expected);
    let mut d=Doc::new();
    let c=&f.components[1];
    let x=d.put(c);
    let vals=[d.text("done"),d.put(&Expr::Call("done#1".into(),vec![],s))];
    let pair=d.row(0,0,&vals);
    let subst=d.row(1,0,&[pair]);
    let empty=d.row(1,0,&[]);
    let args=[1,d.put(&Vec::from_iter(names(c,1))),subst,d.put(&s),0,empty,empty,empty,empty,empty];
    let y=d.row(1,0,&args);
    check(26,d,x,y,4,expanded.root.mutations);
}

fn sharing(file:&File){
    let s=Span::point(1,2);
    let c=&file.components[1];
    let mut f=file.clone();
    f.components[0].derives.push(Binding{name:"clock".into(),expr:Expr::Call("performanceNow".into(),vec![],s),span:s});
    for expr in [Expr::None(s),Expr::Call("range".into(),vec![],s),Expr::Call("performanceNow".into(),vec![],s),
        Expr::List(vec![Expr::Ident("clock".into(),s)],s)]{
        let clock=clock_readers(&f);
        let mut out=vec![Vec::<String>::new(),vec![]];
        for r in &clock{match r{Reader::Call(n)=>out[0].push(n.to_string()),Reader::Derive(n)=>out[1].push(n.to_string())}}
        let mut d=Doc::new();
        let x=d.put(c);
        let p=[d.text("active"),d.put(&expr)];
        let pair=d.row(0,0,&p);
        let y=d.row(1,0,&[pair]);
        let z=d.put(&out);
        if matches!(expr,Expr::None(_)){
            let mut cache=Doc::new();
            let source=cache.put(&f);
            check(95,cache,source,0,0,out.clone());
        }
        let shared=computed(&expr) && !reads(&expr).any(|r|clock.contains(&r));
        check(61,d,x,y,z,if shared{vec![String::from("active")]}else{vec![]});
    }
    let mut icon=c.clone();
    icon.name="Icon".into();
    icon.resources.clear();
    icon.props.clear();
    icon.view=vec![Node::Element{tag:"icon".into(),positional:vec![],attrs:vec![],children:vec![],span:s,instance:0}];
    f.components.push(icon);
    f.components[1].resources.clear();
    let set=BTreeSet::from(["Child".to_owned()]);
    let mut cache=Doc::new();
    let source=cache.put(&f);
    let keys=cache.list(&["App".to_string(),"Child".to_string()]);
    let rows=f.components[0].derives.clone();
    let reply=cache.put(&rows);
    check(94,cache,source,keys,reply,rows);
    for mode in 0..4{
        f.components[1].view=vec![Node::Use{name:"Icon".to_string(),args:vec![],children:vec![],span:s}];
        if mode==1{f.components[1].view.push(Node::Children{span:s});}
        if mode==2{f.components[2].states.push(Binding{name:"local".into(),expr:Expr::None(s),span:s});}
        if mode==3{f.components[1].view.clear();}
        let (main,components,errors)=inline::expand_selective(&f,&set,true);
        assert!(errors.is_empty(),"{errors:?}");
        let mut tmp=f.clone();
        tmp.components[0]=tmp.components[1].clone();
        let (body,errors)=inline::expand_checked_selective(&tmp,true,&set);
        staged_case(body.clone());
        let mut d=Doc::new();
        let x=d.put(&f);
        let y=d.list(&["Child".to_owned()]);
        let fields=[d.put(&body.root),d.put(&errors),d.put(&body.instances)];
        let z=d.row(0,0,&fields);
        check(62,d,x,y,z,components[1].view.clone());
        let mut d=Doc::new();
        let x=d.put(&f);
        let y=d.list(&["Child".to_owned()]);
        let fields=[d.put(&body.root),d.put(&errors),d.put(&body.instances)];
        let z=d.row(0,0,&fields);
        check(91,d,x,y,z,main.body_instances);
    }
}

fn share_jobs(file:&File){
    let mut f=file.clone();
    let c=&mut f.components[1];
    let s=Span::point(8,2);
    c.props.push(Param{name:"tap".into(),ty:Some(TypeExpr::Action(None,s)),span:s});
    let args=vec!["active","tap","unknown"].into_iter().map(|name|Attr{
        name:name.into(),value:Expr::Ident(name.into(),s),span:s,written:true
    }).collect::<Vec<_>>();
    let expected=args.iter().filter(|a|c.props.iter().any(|p|p.name==a.name&&!p.ty.as_ref().is_some_and(is_action)))
        .map(|a|a.value.clone()).collect::<Vec<_>>();
    let view=vec![Node::Use{name:c.name.clone(),args,children:vec![],span:s}];
    let mut d=Doc::new();
    let x=d.put(&view);
    let y=d.row(1,0,&[]);
    let z=d.put(&f);
    check(66,d,x,y,z,expected);
}

fn visit_rows(){
    for mode in 0..4{
        let mut f=parse("routes nav:\n  home \"/\" Feed\ncomponent App:\n  view:\n    outlet\ncomponent Feed:\n  resource rows = fetch(cursor)\n    pages cursor: string\n    next page => some(page)\n    limit 3\n    as shape string\n  view:\n    text rows.length.toString()\n").unwrap();
        let c=&mut f.components[1];
        let r=&mut c.resources[0];
        let s=r.span;
        if mode!=0 {r.pages=None;r.args.clear();}
        if mode==2 {r.keep=true;}
        let mut reads=vec![];
        if mode==3 {
            reads.push("local#1".to_owned());
            r.args.push(Expr::Ident("local".into(),s));
            c.states.push(Binding{name:"local".into(),expr:Expr::Bool(false,s),span:s});
        }
        let (ex,errors)=inline::expand_checked(&f,true);
        let sp=ex.instances[1].span.unwrap();
        for op in [67,68]{
            let mut d=Doc::new();
            let file=d.put(&f);
            let x=d.row(1,0,&[]);
            let c=d.at(d.at(file,26),1);
            let n=d.put(&Node::Use{name:"Feed".into(),args:vec![],children:vec![],span:sp});
            let empty=d.row(1,0,&[]);
            let frame=d.row(0,0,&[empty,empty,0,x,0,empty,1,0,1,file,empty]);
            let args=[d.text("home"),d.text("@e"),0,1];
            let visit=d.row(0,0,&args);
            let y=d.row(0,0,&[c,n,frame,visit,1,empty,empty]);
            let z=d.list(&reads);
            if op==67{check(op,d,x,y,z,ex.root.resources.clone());}
            else{check(op,d,x,y,z,errors.clone());}
        }
    }
}

fn final_cases(file:&File){
    let s=Span::point(3,4);
    let mut f=file.clone();
    let c=&mut f.components[1];
    c.resources.clear();
    c.props.clear();
    c.view.clear();
    c.states.push(Binding{name:"count".into(),expr:Expr::Number(1.0,s),span:s});
    c.actions.push(Action{name:"test".into(),params:vec![],requires:vec![],body:vec![],span:s});
    let n=Node::Use{name:c.name.clone(),args:vec![],children:vec![Node::Hole(s)],span:s};
    f.components[0].view=vec![n.clone()];
    let (ex,errors)=inline::expand_checked(&f,true);
    for op in [77,78,79]{
        let mut d=Doc::new();
        let file=d.put(&f);
        let x=d.at(d.at(file,26),1);
        let y=d.put(&n);
        let empty=d.row(1,0,&[]);
        let errs=d.row(1,0,&[]);
        let z=if op==77{d.row(0,0,&[empty,errs])}else{d.row(0,0,&[empty,empty,0,errs,0,empty,1,0,1,file,empty])};
        match op{
            77=>check(op,d,x,y,z,errors.clone()),
            78=>check(op,d,x,y,z,ex.root.actions.clone()),
            _=>check(op,d,x,y,z,ex.root.states[1..].to_vec())
        }
    }
    for name in [Some("extra".to_string()),None]{
        f.components[0].view=vec![Node::Slot{name:name.clone(),span:s}];
        let (_,errors)=inline::expand_checked(&f,true);
        let mut d=Doc::new();
        let x=d.put(&name);
        let y=d.put(&s);
        let z=d.row(1,0,&[]);
        check(75,d,x,y,z,errors);
    }
}

fn navigation(file:&File){
    let s=Span::point(9,4);
    let mut f=file.clone();
    let element=|key:bool|Node::Element{
        tag:"column".into(),positional:vec![],attrs:if key{
            vec![Attr{name:"navigationKey".into(),value:Expr::Str("k".into(),s),span:s,written:true}]
        }else{vec![]},children:vec![],span:s,instance:0
    };
    let child=Node::Use{name:"Child".into(),args:vec![],children:vec![],span:s};
    f.components[1].resources.clear();
    f.components[1].props.clear();
    let cond=Expr::Binary(BinOp::Eq,Box::new(Expr::Member(Box::new(Expr::Ident("@e".into(),s)),"name".into(),s)),
        Box::new(Expr::Str("Home".into(),s)),s);
    for routed in [true,false]{
        for key in [false,true]{
            f.components[1].view=vec![element(key)];
            let use_node=if routed{Node::When{tag:0,cond:cond.clone(),then:vec![child.clone()],otherwise:vec![],span:s}}else{child.clone()};
            f.components[0].view=vec![element(true),use_node];
            let (ex,errors)=inline::expand_checked(&f,true);
            assert!(errors.is_empty(),"{errors:?}");
            let expected=match &ex.root.view[1]{Node::When{then,..}=>then.clone(),n=>vec![n.clone()]};
            let mut d=Doc::new();
            let x=d.put(&f);
            let mut body=element(key);
            if let Node::Element{instance,..}=&mut body{*instance=1;}
            let y=d.list(&[body]);
            let fields=[d.text("Home"),d.text("@e"),0,1];
            let visit=if routed{d.row(0,0,&fields)}else{0};
            let z=d.row(0,0,&[visit,0,routed.into()]);
            check(76,d,x,y,z,expected);
        }
    }
    // A nested conditional is at a different region depth, while a
    // use inside a component is in a different parent instance.
    f.components[1].view=vec![element(false)];
    for nested_parent in [false,true]{
        let inner=if nested_parent{
            let mut parent=f.components[1].clone();
            parent.name="Parent".into();
            parent.view=vec![child.clone(),Node::Hole(s)];
            f.components.push(parent);
            Node::Use{name:"Parent".into(),args:vec![],children:vec![],span:s}
        }else{
            Node::When{tag:0,cond:Expr::Bool(true,s),then:vec![child.clone()],otherwise:vec![],span:s}
        };
        f.components[0].view=vec![element(true),Node::When{tag:0,cond:cond.clone(),then:vec![inner],otherwise:vec![],span:s}];
        let (ex,errors)=inline::expand_checked(&f,true);
        assert!(errors.is_empty(),"{errors:?}");
        let Node::When{then,..}=&ex.root.view[1] else{unreachable!()};
        let expected=match &then[0]{Node::When{then,..}=>then.clone(),n=>vec![n.clone()]};
        let mut d=Doc::new();
        let x=d.put(&f);
        let mut body=element(false);
        if let Node::Element{instance,..}=&mut body{*instance=1+u32::from(nested_parent);}
        let y=d.list(&[body]);
        let fields=[d.text("Home"),d.text("@e"),0,1];
        let visit=d.row(0,0,&fields);
        let z=d.row(0,0,&[visit,nested_parent.into(),if nested_parent{1}else{2}]);
        check(76,d,x,y,z,expected);
    }
    f.components[0].view=vec![Node::Use{name:"Unknown".into(),args:vec![],children:vec![],span:s}];
    let (_,prior)=inline::expand_checked(&f,true);
    f.components[0].view.push(Node::Children{span:s});
    let (_,errors)=inline::expand_checked(&f,true);
    assert_eq!(errors.len(),2);
    let mut d=Doc::new();
    let y=d.put(&s);
    let z=d.list(&prior);
    check(75,d,0,y,z,errors);
}

// Compare the terminal preflight with the error produced by a real expansion.
// The depth guard precedes component lookup and recursion detection.
fn depth_cases(){
    let s=Span::point(9,17);
    let node=|name:String|Node::Use{name,args:vec![],children:vec![],span:s};
    for depth in [32usize,33]{
        for terminal in ["Unknown","C0","Leaf"] {
            let mut f=parse("component App:\n  view:\n    text \"ok\"\n").unwrap();
            let base=f.components.pop().unwrap();
            let path=(0..=depth).map(|i|format!("C{i}")).collect::<Vec<_>>();
            let n=node(terminal.into());
            for (i,name) in path.iter().enumerate(){
                let mut c=base.clone();
                c.name=name.clone();
                c.view=vec![if i==depth{n.clone()}else{node(path[i+1].clone())}];
                f.components.push(c);
            }
            let mut leaf=base;
            leaf.name="Leaf".into();
            f.components.push(leaf);
            let (_,errors)=inline::expand_checked(&f,true);
            assert_eq!(errors.is_empty(),depth==32 && terminal=="Leaf");
            let mut d=Doc::new();
            let x=d.put(&n);
            let fields=[d.put(&f),d.list(&path),checked_count(depth),d.row(1,0,&[]),0];
            let y=d.row(0,0,&fields);
            let z=d.row(1,0,&[]);
            check(50,d,x,y,z,errors);
        }
    }
}

fn body_predicates(file:&File){
    let (nested,set)=retained_use(file);
    for compiled in [set,BTreeSet::from(["Child".to_owned()]),BTreeSet::new()]{
        let c=&nested.components[1];
        let mut d=Doc::new();
        let x=d.put(c);
        let y=d.list(&compiled.iter().cloned().collect::<Vec<_>>());
        check(41,d,x,y,0,eligible(c,&compiled));
    }
    let (expanded,errors)=inline::expand_checked(file,true);
    assert!(errors.is_empty());
    let mut changed=expanded.root.clone();
    changed.states.clear();
    let mut empty=file.clone();
    empty.components.clear();
    let (_,refused)=inline::expand_checked(&empty,true);
    for (source,diagnostics) in [(&expanded.root,&errors),(&changed,&errors),(&expanded.root,&refused)]{
        let mut d=Doc::new();
        let x=d.put(source);
        let y=d.put(&expanded.root);
        let z=d.list(diagnostics);
        check(42,d,x,y,z,ready(source,&expanded,diagnostics));
    }
}

fn call_targets(){
    let s=Span::point(5,8);
    for value in [Expr::Bool(false,s),Expr::Ident("deliver".into(),s),Expr::Call("deliver".into(),vec![],s)]{
        let (f,n)=callback_input(value.clone());
        let (_,errors)=inline::expand_checked(&f,true);
        // Only the first diagnostic belongs to preparation. The later
        // calls::resolve refusal is compared in the integrated probe.
        let invalid=matches!(value,Expr::Bool(..));
        if invalid{
            assert_eq!(errors.len(),2);
            assert_eq!(errors[0].id,"syntax-call-target");
            assert_eq!(errors[1].message,"`?` is not an action");
        }else{assert!(errors.is_empty(),"{errors:?}");}
        let mut d=Doc::new();
        let file=d.put(&f);
        let x=d.at(d.at(file,26),1);
        let y=d.put(&n);
        let fields=[d.at(d.at(x,1),0),d.at(d.at(y,1),0),d.put(&value)];
        let job=d.row(0,0,&fields);
        let jobs=d.row(1,0,&[job]);
        let empty=d.row(1,0,&[]);
        let errs=d.row(1,0,&[]);
        let z=d.row(0,0,&[jobs,empty,0,errs,0,empty,1,0,1,file,empty]);
        check(54,d,x,y,z,errors[..usize::from(invalid)].to_vec());
    }
}

// A direct dispatcher call with a completed child reply. Construct
// the six input columns independently of the K planner.
fn body_reply(){
    let mut f=parse(include_str!("device.txt")).unwrap();
    let mut leaf=f.components[1].clone();
    leaf.name="Leaf".into();
    leaf.props.clear();
    leaf.resources.clear();
    leaf.view=vec![Node::Hole(Span::point(1,1))];
    f.components[1].resources.clear();
    f.components[1].view=vec![Node::Use{name:leaf.name.clone(),args:vec![],children:vec![],span:Span::point(2,1)}];
    f.components.push(leaf);
    let compiled=BTreeSet::from(["Child".to_string()]);
    let (main,components,errors)=inline::expand_selective(&f,&compiled,true);
    assert!(errors.is_empty() && main.body_instances.contains_key("Child"));
    let mut child=f.clone();
    child.components[0]=f.components[1].clone();
    let (body,errors)=inline::expand_checked_selective(&child,true,&compiled);
    let mut d=Doc::new();
    let parts=[d.list(&f.components),d.row(1,0,&[]),d.row(1,0,&[]),d.row(1,0,&[]),d.row(1,0,&[]),d.row(1,0,&[])];
    let plan=d.row(0,0,&parts);
    let fields=[d.put(&body.root),d.list(&errors),d.list(&body.instances)];
    let reply=d.row(0,0,&fields);
    check(57,d,plan,1,reply,components[1].view.clone());
}
