// Reference inputs with no prop substitutions. For the second call the
// identity substitution supplies the original request fields. The adapter
// also exercises non-identity replies from the original crate.
fn requests() {
    let s=Span::at(6,2,9,3);
    let id=|name:&str|Expr::Ident(name.into(),s);
    let mut file=parse(include_str!("device.txt")).unwrap();
    let mut c=file.components[1].clone();
    c.props.clear();
    c.view.clear();
    let mut r=c.resources[0].clone();
    r.gate=None;
    r.source="fetch".into();
    r.name="rows".into();
    let m=MutationDecl{name:"save".into(),shape:TypeExpr::Named("number".into(),s),mode:MutationMode::Newest,
        refreshes:vec![("rows".into(),s),("vp".into(),s)],then:None,span:s};
    file.components[0].provides.clear();
    let child=Node::Use{name:c.name.clone(),args:vec![],children:vec![],span:s};
    let component=c.name.clone();
    for mode in 0..7{
        c.resources=vec![r.clone()];
        c.mutations.clear();
        c.states.clear();
        let mut gates=vec![];
        let mut view=child.clone();
        if mode==1 || mode==4 {
            c.mutations.push(m.clone());
            let mut fact=r.clone();
            fact.source="exactViewport".into();
            fact.name="vp".into();
            c.resources.push(fact);
        }
        if mode==2 {
            c.resources[0].each=Some(ResourceEach{item:"row".into(),list:id("all"),key:None,span:s});
        }
        if mode==3 || mode==4 || mode==6 {
            gates.push(Some(id("go")));
            view=Node::When{tag:0,cond:id("go"),then:vec![view],otherwise:vec![],span:s};
            c.resources[0].gate=Some(id("on"));
        }
        if mode==5 {
            gates.push(None);
            view=Node::Each{tag:0,var:"item".into(),index:None,list:id("items"),key:id("item"),body:vec![view],span:s};
        }
        if mode==6 {
            c.states.push(Binding{name:"foo".into(),expr:id("start"),span:s});
            c.resources[0].args=vec![id("foo#1")];
        }
        let names=Vec::from_iter(names(&c,1));
        let mut d=Doc::new();
        let x=d.put(&c);
        check(22,d,x,1,0,names.clone());
        file.components[0].view=vec![view];
        file.components[1]=c.clone();
        let (expanded,errors)=inline::expand_checked(&file,false);
        staged_case(expanded.clone());
        let mut doc=Doc::new();
        let x=doc.put(&c);
        let args=[1,doc.put(&names),doc.row(1,0,&[]),doc.put(&s),0,doc.put(&gates),
            doc.row(1,0,&[]),doc.row(1,0,&[]),doc.row(1,0,&[]),doc.row(1,0,&[])];
        let y=doc.row(1,0,&args);
        let plan=doc.run(24,x,y,0);
        for task in doc.get::<Vec<usize>>(doc.at(plan,2)){
            let task=task as u64;
            let r=doc.at(doc.at(x,8),doc.at(task,0) as usize);
            doc.reply(task,2,r);
        }
        let answer=doc.run(25,x,y,plan);
        assert_eq!(doc.get::<Vec<ResourceDecl>>(doc.at(answer,3)),expanded.root.resources.iter().filter(|r|!inline::reads_device(r)).cloned().collect::<Vec<_>>(),"resource {mode}");
        assert_eq!(doc.get::<Vec<MutationDecl>>(doc.at(answer,4)),expanded.root.mutations);
        assert_eq!(doc.get::<Vec<OwnedRow>>(doc.at(answer,5)),expanded.owned);
        assert_eq!(doc.get::<Vec<SyntaxError>>(doc.at(answer,7)),errors,"errors {mode}");
        // Replay the two independent entry points, including every
        // diagnostic, against the corresponding Rust outputs.
        for column in [3,4,5,7] {
            let mut d=Doc::new();
            let x=d.put(&c);
            let args=[1,d.put(&names),d.row(1,0,&[]),d.put(&s),0,d.put(&gates),
                d.row(1,0,&[]),d.row(1,0,&[]),d.row(1,0,&[]),d.row(1,0,&[])];
            let y=d.row(1,0,&args);
            let z=column;
            match column {
                3=>check(26,d,x,y,z,expanded.root.resources.iter().filter(|r|!inline::reads_device(r)).cloned().collect::<Vec<_>>()),
                4=>check(26,d,x,y,z,expanded.root.mutations.clone()),
                5=>check(26,d,x,y,z,expanded.owned.clone()),
                _=>check(26,d,x,y,z,errors.clone())
            }
        }
    }
    c.mutations.clear();
    c.resources=vec![r];
    c.resources[0].args=vec![id("a#3")];
    c.states=vec![
        Binding{name:"a#3".into(),expr:id("b#3"),span:s},
        Binding{name:"b#3".into(),expr:Expr::List(vec![id("a#3"),id("rows")],s),span:s}];
    for owner in [Owner::Root,Owner::Instance,Owner::Arm{tag:1,arm:0}]{
        let owners=vec![owner,Owner::Instance];
        let owned=vec![OwnedRow{name:"rows".into(),component:component.clone(),span:s,shown:None}];
        let mut errors=vec![];
        let early=early_states(&c,&owners,&owned,&mut errors);
        let mut ex=Expanded{root:c.clone(),owners:owners.clone(),owned:owned.clone(),early:early.clone(),..Default::default()};
        ex.state_instances=vec![0,1];
        ex.requests.insert("rows".into(),(owner,u32::MAX));
        ex.curried_args.insert("arg".into(),(id("a"),owner));
        ex.region_instances.insert(u32::MAX,1);
        expansion_case(ex);
        for op in [27,28] {
            let mut doc=Doc::new();
            let x=doc.put(&c);
            let args=[doc.put(&owners),doc.put(&owned)];
            let y=doc.row(1,0,&args);
            let z=doc.row(1,0,&[]);
            if op==27{check(op,doc,x,y,z,Vec::from_iter(early.clone()));}
            else{check(op,doc,x,y,z,errors.clone());}
        }
    }
}
