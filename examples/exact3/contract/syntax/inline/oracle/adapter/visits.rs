    let visit=ctx.route_entry.as_ref().map_or(0,|v|{
        let fields=[d.text(&v.route),d.text(&v.entry),v.parent_instance.into(),v.depth as u64];
        d.row(0,0,&fields)
    });
    let fields=[component,x,frame,visit,ctx.gates.len() as u64,
        d.list(&ctx.extra_states.iter().map(|(b,_,_)|b.clone()).collect::<Vec<_>>()),
        d.list(&ctx.extra_states.iter().map(|(_,o,_)|*o).collect::<Vec<_>>())];
    let input=d.row(0,0,&fields);
    let visit_plan=d.run(63,result,input,0);
    let tasks=d.at(visit_plan,4);
    if !d.fields(tasks).is_empty(){
        let entry:String=d.get(d.at(d.at(visit_plan,6),2));
        let visit_row=BTreeMap::from([(entry,"@rv".to_owned())]);
        let mut rename=Subst::values(&visit_row,records);
        for pair in d.get::<Vec<usize>>(d.at(visit_plan,5)){
            let pair=pair as u64;
            let expr=subst_expr(&d.get(d.at(pair,1)),&mut rename);
            let p=d.put(&expr);
            d.reply(pair,1,p);
        }
        let bindings=d.run(64,result,visit_plan,0);
        let mut vars:BTreeMap<String,Expr>=d.fields(bindings).iter()
            .map(|&p|(d.get(d.at(p,0)),d.get(d.at(p,1)))).collect();
        for (binding,expr) in derives.iter(){
            let mut subst=Subst::new(&vars,records).with_value_only(&value_names);
            let e=subst_expr(expr,&mut subst);
            vars.insert(binding.name.clone(),e);
        }
        for task in d.get::<Vec<usize>>(tasks){
            let task=task as u64;
            let r:ResourceDecl=d.get(d.at(task,0));
            if r.pages.is_some(){continue;}
            let mut subst=Subst::new(&vars,records).with_value_only(&value_names);
            let args:Vec<_>=r.args.iter().map(|e|subst_expr(e,&mut subst)).collect();
            let gate=r.gate.as_ref().map(|e|subst_expr(e,&mut subst));
            let mut reads=BTreeSet::new();
            for e in args.iter().chain(&gate){super::subst::SubstitutionValue::free_names(e,&mut reads);}
            let replies=[d.put(&args),d.put(&gate),d.put(&Vec::from_iter(reads))];
            for (index,p) in replies.into_iter().enumerate(){d.reply(task,index+2,p);}
        }
    }
    let resources=d.run(65,result,input,visit_plan);
    ctx.extra_resources.extend(d.get::<Vec<ResourceDecl>>(resources));
    ctx.errors=d.get(errors);
    let owned:BTreeMap<String,String>=d.get::<Vec<(String,String)>>(d.at(visit_plan,0)).into_iter().collect();
    let lifted_resources:BTreeMap<String,String>=d.get::<Vec<(String,String)>>(d.at(visit_plan,1)).into_iter().collect();
    let action_resource_lookups:Vec<(String,Expr)>=d.fields(d.at(visit_plan,2)).iter()
        .map(|&p|(d.get(d.at(p,0)),d.get(d.at(p,1)))).collect();
    let routed=d.at(visit_plan,3)!=0;
