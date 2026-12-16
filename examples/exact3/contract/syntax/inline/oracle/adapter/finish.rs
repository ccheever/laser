    let expr_map=|d:&crate::inline_loan::Doc,rows:u64|->BTreeMap<String,Expr>{
        d.fields(rows).iter().map(|&p|(d.get(d.at(p,0)),d.get(d.at(p,1)))).collect()
    };
    let mut child_subst=expr_map(&d,d.at(result,0));
    let names:BTreeMap<_,_>=d.get::<Vec<(String,String)>>(d.at(result,1)).into_iter().collect();
    let resolve=|scope:&BTreeMap<String,Expr>|{
        let mut base=Subst::new(scope,records).with_value_only(&value_names).with_resources(&lifted_resources);
        derives.iter().map(|(b,e)|Binding{expr:subst_expr(e,&mut base),..(*b).clone()}).collect::<Vec<_>>()
    };
    let resolved=d.list(&resolve(&child_subst));
    let values=d.run(69,result,resolved,0);
    child_subst=expr_map(&d,values);
    ctx.output.record(ctx.stage,4,&d.get::<Vec<Thunk>>(d.at(result,2)),&0u32,&0u32);
    if !owned.is_empty(){
        ctx.output.record(ctx.stage,3,&d.get::<Vec<(String,String)>>(d.at(visit_plan,0)),&owner,&instance);
        let thens=super::owned::lift(c,n,&owned,&child_subst,&value_names,*span,routed,ctx);
        ctx.output.record(ctx.stage,6,&thens,&0u32,&instance);
    }
    let mut child=Subst::new(&child_subst,records).with_value_only(&value_names).with_resources(&lifted_resources);
    let states=d.run(70,result,component,0);
    for mut b in d.get::<Vec<Binding>>(states){
        b.expr=subst_expr(&b.expr,&mut child);
        ctx.output.record(ctx.stage,5,&b,&owner,&instance);
    }
    let bindings=d.run(71,result,input,visit_plan);
    if bindings!=0{
        let mut scope=expr_map(&d,bindings);
        for b in resolve(&scope){scope.insert(b.name,b.expr);}
        let mut fields=Vec::new();
        for (name,expr) in &scope{
            let row=[d.text(name),d.put(expr)];
            fields.push(d.row(0,0,&row));
        }
        let full=d.row(1,0,&fields);
        let jobs=d.run(72,result,input,full);
        let mut shared=Subst::new(&scope,records).with_value_only(&value_names).with_resources(&lifted_resources).into_calls(&scope);
        for task in d.get::<Vec<usize>>(jobs){
            let task=task as u64;
            let action=d.at(task,0);
            let map=d.at(task,1);
            let stmts=d.get::<Vec<Stmt>>(d.at(action,3));
            let reply=if map==full{
                subst_stmts(&stmts,&mut shared,&names)
            }else{
                let local=expr_map(&d,map);
                let mut caller=Subst::new(&local,records).with_value_only(&value_names).with_resources(&lifted_resources).into_calls(&scope);
                subst_stmts(&stmts,&mut caller,&names)
            };
            let row=d.list(&reply);
            d.reply(action,3,row);
        }
        let actions=d.run(73,result,jobs,0);
        ctx.output.record(ctx.stage,6,&d.get::<Vec<Action>>(actions),&0u32,&instance);
    }
    let slots=[d.at(y,3),d.list(&ctx.errors)];
    let args=d.row(0,0,&slots);
    let slot=d.run(74,component,x,args);
    ctx.errors=d.get(slots[1]);
    let fill=(slot!=0).then(||Rc::new(Fill{
        nodes:d.get(d.at(slot,0)),
        named:d.get::<Vec<(String,Vec<Node>)>>(d.at(slot,1)).into_iter().collect(),
        subst:subst.map().clone(),value_only:subst.value_only.clone(),
        provider_depth:ctx.provides.len(),outer:ctx.fill.clone(),instance:ctx.instance,path:ctx.path.clone()
    }));
