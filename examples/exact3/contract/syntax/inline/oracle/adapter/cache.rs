    let records=ctx.records;
    let output=&mut ctx.output;
    let key=output.text(&c.name);
    let prior=output.run(92,ctx.stage,key,0);
    let bindings:Vec<Binding>=if prior!=0 {
        output.get(prior)
    }else{
        match resolved_derives(c){
            Ok(list)=>{
                let rows=list.into_iter().map(|(b,expr)|Binding{expr,..b.clone()}).collect::<Vec<_>>();
                let reply=output.list(&rows);
                let stored=output.run(92,ctx.stage,key,reply);
                output.get(stored)
            }
            Err(e)=>{
                ctx.errors.push(e);
                c.derives.iter().map(|b|Binding{expr:absent(b.span),..b.clone()}).collect()
            }
        }
    };
    let derives=bindings.iter().map(|b|(b,b.expr.clone())).collect::<Vec<_>>();
