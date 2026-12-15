fn stmts_pure_local(stmts:&[Stmt])->bool {
    let mut tags=Vec::new();
    statements(stmts,&mut tags,&mut |_|{});
    cl_ffi::ffi::cl_components_pure(&tags).unwrap()
}
fn statements<'a>(body:&'a [Stmt],tags:&mut Vec<u32>,f:&mut impl FnMut(&'a Expr)){
    for stmt in body{
        match stmt{
            Stmt::Assign{expr,..}=>{tags.push(0);f(expr);}
            Stmt::Let{expr,..}=>{tags.push(1);f(expr);}
            Stmt::If{cond,then,otherwise,..}=>{
                tags.push(2);f(cond);statements(then,tags,f);statements(otherwise,tags,f);
            }
            Stmt::Match{subject,some,none,..}=>{
                tags.push(3);f(subject);statements(&some.1,tags,f);statements(none,tags,f);
            }
            Stmt::MatchArms{subject,arms,..}=>{
                tags.push(4);f(subject);
                for a in arms {statements(&a.body,tags,f);}
            }
            _=>tags.push(5)
        }
    }
}
fn all_value_props_read(c:&Component,ct:&ComponentTypes)->bool{
    reads(c,Some(ct),&mut BTreeSet::new())
}
pub(crate) fn extra_framed_reads<'a>(c:&'a Component,names:&mut BTreeSet<&'a str>){
    assert!(reads(c,None,names));
}
fn reads<'a>(c:&'a Component,ct:Option<&ComponentTypes>,names:&mut BTreeSet<&'a str>)->bool{
    let mut keys=BTreeMap::<&str,u32>::new();
    let mut events=Vec::new();
    let mut emit=|origin:u32,e:&'a Expr|{
        for n in e.walk(){
            if let Expr::Ident(s,_)|Expr::Call(s,_,_)=n{
                let next=keys.len() as u32;
                events.extend([origin,*keys.entry(s.as_str()).or_insert(next)]);
            }
        }
    };
    for s in &c.states {emit(0,&s.expr);}
    for a in &c.actions {statements(&a.body,&mut vec![],&mut |e|emit(1,e));}
    for d in &c.derives {emit(5,&d.expr);}
    for n in Node::walk(&c.view){
        match n{
            Node::Element{attrs,positional,..}=>{
                for a in attrs{
                    for e in contract_syntax::inline::attribute_values(a){emit(2,e);}
                    if contract_analyze::is_handler(&a.name,&a.value){emit(3,&a.value);}
                }
                for e in positional{emit(6,e);}
            },
            Node::Use{args,..}=>for a in args{emit(4,&a.value);},
            Node::WithStyle{attrs,..}=>for e in attrs.iter().flat_map(contract_syntax::inline::attribute_values){emit(2,e);},
            _=>{}
        }
        if !matches!(n,Node::Element{..}){for e in n.exprs(){emit(6,e);}}
    }
    let mut props=Vec::new();
    if let Some(ct)=ct{
        for (p,t) in c.props.iter().zip(&ct.props){
            let next=keys.len() as u32;
            props.push(if matches!(t,Ty::Action(_)){u32::MAX}else{*keys.entry(&p.name).or_insert(next)});
        }
    }
    let mut mask=vec![0;keys.len()];
    let rc=cl_ffi::ffi::cl_components_reads(&events,&props,ct.is_some(),&mut mask).unwrap();
    assert!(rc<=1);
    names.extend(keys.into_iter().filter_map(|(n,i)|(mask[i as usize]==1).then_some(n)));
    rc==0
}
