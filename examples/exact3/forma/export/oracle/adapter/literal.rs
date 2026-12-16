        let p=&planned[i];
        match (disposition(p,true),p){
            (1,Planned::Colour{why:Some((b,w)),..})|(1,Planned::Report(b,w))=>Fallback::Report(b.clone(),w.clone()),
            (2,_)=>Fallback::Literal(Ok(vec![])),
            (3,Planned::Kind(_,ops))|(3,Planned::Colour{ops,..})=>Fallback::Literal(Ok(ops.clone())),
            (5,Planned::Colour{why:Some(bw),..})=>Fallback::Literal(Err(bw.clone())),
            _=>unreachable!()
        }
    };
