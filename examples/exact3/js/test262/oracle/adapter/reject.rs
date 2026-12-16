    let syntax=front_end(own,program.kind);
    let origin=graph.origin(&message);
    let class=crate::ffi::t262_rejection(syntax.is_err(),matches!(syntax,Ok(Some(_))),
        matches!(origin,Some(Origin::Unresolved(_))),matches!(origin,Some(Origin::Link(_)))).unwrap();
    Err(match (class,origin){
        (1,_)=>{
            let (detail,at)=syntax.unwrap_err();
            Refused::Error{phase:Phase::Parse,name:"SyntaxError".into(),detail,at:at.map(|at|base+at)}
        }
        (2,Some(Origin::Unresolved(why)))=>unsupported("ibex3.resolve",&why),
        (3,Some(Origin::Link(detail)))=>Refused::Error{phase:Phase::Resolution,
            name:"SyntaxError".into(),detail,at:Some(base+syntax.unwrap().unwrap())},
        (4,_)=>unsupported("ibex3.compile",&message),
        _=>unreachable!(),
    })
}
