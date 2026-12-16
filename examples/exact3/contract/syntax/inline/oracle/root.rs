fn root_cases(file:&File){
    let mut f=file.clone();
    f.components[0].view.clear();
    for c in &mut f.components{for r in &mut c.resources{r.gate=None;}}
    let (ex,errors)=inline::expand_checked(&f,true);
    assert!(errors.is_empty());
    let mut d=Doc::new();
    let x=d.put(&f);
    check(46,d,x,5,0,ex.root.states);
    let mut d=Doc::new();
    let x=d.put(&f);
    check(46,d,x,8,0,ex.root.resources);
    f.components.clear();
    let (_,errors)=inline::expand_checked(&f,true);
    one(46,&f,errors);
}
fn typed_args(expr:&Expr,file:&File){
    let s=Span::point(13,17);
    let none=Expr::None(s);
    let empty=Expr::List(vec![],s);
    let vars=vec![expr.clone(),Expr::Unary(UnOp::Not,Box::new(none.clone()),s),empty.clone(),none.clone(),Expr::Some(Box::new(none.clone()),s),
        Expr::Ident("a".into(),s),Expr::Typed(Box::new(empty),TypeExpr::Infer(s),s),
        Expr::Arrow{params:vec![],body:Box::new(none),span:s}];
    for e in &vars {one(39,e,untyped_leaf(e));}
    for ty in [TypeExpr::Named("number".into(),s),TypeExpr::Action(None,s),
        TypeExpr::Option(Box::new(TypeExpr::Enum(vec!["a".into()],s)),s),TypeExpr::List(Box::new(TypeExpr::Enum(vec!["a".into()],s)),s)]{
        let mut c=file.components[1].clone();
        c.props[0].ty=Some(ty);
        let types=BTreeMap::from([(c.name.clone(),vec![(c.props[0].name.clone(),c.props[0].ty.clone())])]);
        let mut nodes=vec![Node::Use{name:c.name.clone(),args:vars.iter().cloned().map(|value|Attr{name:c.props[0].name.clone(),value,span:s,written:false}).collect(),children:vec![],span:s}];
        let mut d=Doc::new();
        let x=d.put(&nodes);
        let row=[d.text(&c.name),d.list(&c.props)];
        let pair=d.row(0,0,&row);
        let y=d.row(1,0,&[pair]);
        ascribe_use_args(&mut nodes,&types);
        check(40,d,x,y,0,nodes);
    }
}

// Give the reducer the completed child traversal and action resolution
// replies. The oracle computes the early set independently in Rust.
fn expansion_case(ex:Expanded){
    let mut d=Doc::new();
    let a=d.put(&ex);
    let pass=d.row(0,0,&[d.at(a,0),d.at(a,2),d.at(a,5),d.at(a,6)]);
    let context=d.row(0,0,&[d.at(a,1),d.at(a,3),d.at(a,7),d.at(a,8),d.at(a,9),d.at(a,10),d.at(a,4),d.at(a,12)]);
    let errors=d.row(1,0,&[]);
    check(80,d,pass,context,errors,ex);
}

// Rebuild a Rust result one event at a time, using the order in which
// expansion visits children. Feed maps in reverse to check K ordering.
fn staged_case(ex:Expanded){
    let mut d=Doc::new();
    let mut c=ex.root.clone();
    let view=d.put(&std::mem::take(&mut c.view));
    let mut events=vec![];
    for inst in &ex.instances[1..] {
        let id=d.put(inst);
        events.push(d.row(0,0,&[id]));
    }
    for (&k,&v) in ex.region_instances.iter().rev(){
        events.push(d.row(0,1,&[k.into(),v.into()]));
    }
    for (k,(expr,owner)) in ex.curried_args.iter().rev(){
        let row=[d.put(k),d.put(expr),d.put(owner)];
        events.push(d.row(0,2,&row));
    }
    for (k,(owner,id)) in ex.requests.iter().rev(){
        let row=[d.list(&[(k.clone(),k.clone())]),d.put(owner),u64::from(*id)];
        events.push(d.row(0,3,&row));
    }
    let thunks=d.put(&ex.thunks);
    events.push(d.row(0,4,&[thunks]));
    for (i,b) in c.states.drain(..).enumerate(){
        let row=[d.put(&b),d.put(&ex.owners[i]),ex.state_instances[i].into()];
        events.push(d.row(0,5,&row));
    }
    for (i,act) in c.actions.drain(..).enumerate(){
        let row=[d.list(&[act]),0,ex.action_instances[i].into()];
        events.push(d.row(0,6,&row));
    }
    let fields=[d.put(&std::mem::take(&mut c.resources)),d.put(&std::mem::take(&mut c.mutations)),d.put(&ex.owned)];
    events.push(d.row(0,7,&fields));
    let fields=[d.put(&c),d.put(&ex.body_instances),d.list(&ex.unexpanded.iter().cloned().collect::<Vec<_>>()),0,0,d.put(&ex.instances[0])];
    let x=d.row(0,0,&fields);
    let y=d.row(1,0,&events);
    check(84,d,x,y,view,ex);
}

fn frame_cases(){
    let f=parse(include_str!(concat!(env!("here"),"/fill.txt"))).unwrap();
    let (ex,errors)=inline::expand_checked(&f,true);
    assert!(errors.is_empty());
    for name in [None,Some("title".to_owned())]{
        let mut d=Doc::new();
        let x=d.put(&f);
        let y=d.put(&name);
        check(89,d,x,y,0,ex.thunks.clone());
        let mut d=Doc::new();
        let x=d.put(&f);
        let y=d.put(&name);
        check(90,d,x,y,0,ex.instances[2..].to_vec());
    }
}

// Retry with each output independently one element short. A prefix may
// be dirty on refusal, so read only the count canaries until success.
fn publication_limits(d:&Doc,root:u64){
    let n=d.0.len()*4;
    let mut lens=[n;6];
    for trial in 0..8{
        let mut cap=lens;
        if (1..=6).contains(&trial){
            if cap[trial-1]==0 {continue}
            cap[trial-1]-=1;
        }
        let mut input=d.0.clone();
        if trial!=7{input.resize(n,0);}
        let mut counts=[u32::MAX;5];
        let id=inline_ffi::cs_in_publish(root.try_into().unwrap(),&mut input,&mut counts,
            &mut vec![0;cap[0]],&mut vec![0;cap[1]],&mut vec![0;cap[2]],
            &mut vec![0;cap[3]],&mut vec![0;cap[4]],&mut vec![0;cap[5]]).unwrap();
        if trial==0 {
            assert_ne!(id,u32::MAX);
            let [r,c,g,e,b]=counts.map(|i|i as usize);
            assert_eq!(r,id as usize+1);
            lens=[4*r,c,2*g,g,e,b];
        }else{
            assert_eq!(id,u32::MAX,"short loan {trial}");
            assert_eq!(counts,[u32::MAX;5]);
        }
    }
}

// Inline only transports numeric syntax. Check the operands after the
// typed argument pass, including values which fail Rust PartialEq.
fn number_cases(){
    let sp=Span::point(1,1);
    let ty=TypeExpr::Enum(vec!["Low".into()],sp);
    let props=BTreeMap::from([("Child".into(),vec![("arg".into(),Some(ty.clone()))])]);
    let number=|nodes:&[Node]|{
        let Node::Use{args,..}=&nodes[0] else{unreachable!()};
        let Expr::Typed(e,..)=&args[0].value else{unreachable!()};
        let Expr::Number(n,_)=**e else{unreachable!()};
        n
    };
    for value in [0.0,-0.0,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(0xfff8000000000042)]{
        let arg=Attr{name:"arg".into(),value:Expr::Number(value,sp),span:sp,written:true};
        let mut nodes=vec![Node::Use{name:"Child".into(),args:vec![arg],children:vec![],span:sp}];
        let mut d=Doc::new();
        let x=d.put(&nodes);
        let fields=[d.text("Child"),d.list(&[Param{name:"arg".into(),ty:Some(ty.clone()),span:sp}])];
        let pair=d.row(0,0,&fields);
        let y=d.row(1,0,&[pair]);
        ascribe_use_args(&mut nodes,&props);
        let result=d.run(40,x,y,0);
        let actual=number(&d.get::<Vec<Node>>(result));
        let expected=number(&nodes);
        if expected.is_nan(){assert!(actual.is_nan())}else{assert_eq!(actual.to_bits(),expected.to_bits())}
    }
}
