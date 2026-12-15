    pub fn new(plan: &'a Plan) -> Result<Self, Refusal> {
        let [sources, resources, inputs, slots, derives, mutations, refresh] = entry_rows(plan);
        let mut out=vec![0;plan.resources.len()+2];
        let status=k::web_rust_bake_entry_new(&plan.code,&sources,&resources,&inputs,&slots,&derives,&mutations,&refresh,&mut out).unwrap();
        if status==1 {return Err(Refusal::new("web.rust-bake-plan","The plan selects no Rust data source"))}
        let name=plan.str(exact_plan::StrId(out[0]));
        let err=|message:String| Refusal::new("web.rust-bake-carrier",message).at(name);
        if status==2 {
            let reason="Arguments are not known at publication";
            return Err(err(plan.resources.iter().find(|r| plan.str(r.source)==name)
                .map_or_else(||reason.into(),|r|crate::list_maximum::without_carrier(plan,r.ty,plan.str(r.name),reason))))
        }
        if status==3 {
            let r=&plan.resources[out[1] as usize];
            return Err(err(crate::list_maximum::without_carrier(plan,r.ty,plan.str(r.name),
                "The source still needs a carrier for runtime arguments or refresh")))
        }
        if status==4 {
            let r=&plan.mutations[out[1] as usize];
            return Err(err(crate::list_maximum::without_carrier(plan,r.ty,plan.str(r.name),
                "An app mutation needs a runtime carrier")))
        }
        let reads=resource_steps(plan).map_err(|reason|Refusal::new("web.rust-bake-plan",reason).at(name))?;
        if status!=0 {return Err(Refusal::new("web.rust-bake-plan","Invalid plan view").at(name))}
        let known:Vec<bool>=out[2..].iter().map(|&x|x==1).collect();
        let names=plan.resources.iter().zip(&known).filter(|(_,v)|**v).map(|(r,_)|plan.str(r.source)).collect();
        Ok(Self{plan,known,name,names,reads})
    }
