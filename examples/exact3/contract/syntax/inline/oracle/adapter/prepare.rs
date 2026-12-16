    let mut d=crate::inline_loan::Doc::new();
    let x=d.put(node);
    let file=d.put(ctx.file);
    let parts=[file,d.list(&ctx.path),ctx.depth.into(),
        d.list(&ctx.discarded_slots.iter().cloned().collect::<Vec<_>>()),ctx.site_depth as u64];
    let y=d.row(0,0,&parts);
    let errors=d.list(&ctx.errors);
    let pre=d.run(47,x,y,errors);
    if pre==0{ctx.errors=d.get(errors);return None;}
    let c=&ctx.file.components[d.at(pre,0) as usize];
    let rename=d.at(pre,1)!=0;
    let component=d.at(d.at(file,26),d.at(pre,0) as usize);
    let plan=d.run(48,component,x,0);
    for task in d.get::<Vec<usize>>(plan){
        let task=task as u64;
        let arg=d.at(task,1);
        let value=if arg==0{
            let key=d.get::<String>(d.at(d.at(task,0),0));
            d.put(&ctx.file.prop_default(&c.name,&key).cloned())
        }else{
            d.put(&subst_expr(&d.get(d.at(arg,1)),subst))
        };
        d.reply(task,2,value);
    }
    let mut provides=Vec::new();
    for (key,value) in &ctx.provides{
        let pair=[d.text(key),d.put(value)];
        provides.push(d.row(0,0,&pair));
    }
    let fields=[plan,d.row(1,0,&provides),ctx.typed_props.into(),errors,(*ctx.counter).into(),
        d.list(&ctx.arms),ctx.instances.len() as u64,ctx.instance.into(),ctx.capture_callers.into(),
        file,d.list(&crate::HOST_COMMANDS.iter().map(|s|s.to_string()).collect::<Vec<_>>())];
    let frame=d.row(0,0,&fields);
    let result=d.run(49,component,x,frame);
    ctx.errors=d.get(errors);
    let info=d.at(result,6);
    *ctx.counter=d.get(d.at(info,0));
    let n=*ctx.counter;
    let owner=d.get::<Owner>(d.at(info,1));
    let instance=d.get::<u32>(d.at(info,2));
    let row=d.at(info,3);
    ctx.instances.push(Instance{
        component:d.get(d.at(row,0)),parent:Some(d.get(d.at(d.at(row,1),0))),span:d.get(d.at(row,2))
    });
    let mut child_subst:BTreeMap<String,Expr>=d.fields(d.at(result,0)).iter()
        .map(|&p|(d.get(d.at(p,0)),d.get(d.at(p,1)))).collect();
    let mut names:BTreeMap<_,_>=d.get::<Vec<(String,String)>>(d.at(result,1)).into_iter().collect();
    ctx.thunks.extend(d.get::<Vec<Thunk>>(d.at(result,2)));
    let mut captures:Vec<(Param,Expr,String)>=d.fields(d.at(result,3)).iter()
        .map(|&p|(d.get(d.at(p,0)),d.get(d.at(p,1)),d.get(d.at(p,2)))).collect();
    let called:BTreeMap<String,(String,Vec<Expr>,crate::Span)>=d.fields(d.at(result,4)).iter()
        .map(|&p|(d.get(d.at(p,0)),(d.get(d.at(p,1)),d.get(d.at(p,2)),d.get(d.at(p,3))))).collect();
    for &p in d.fields(d.at(result,5)){
        ctx.curried_args.insert(d.get(d.at(p,0)),(d.get(d.at(p,1)),owner));
    }
    let value_names=value_names(c);
