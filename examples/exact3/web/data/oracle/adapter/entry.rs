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
                .map_or_else(||reason.into(),|r|super::without_carrier(plan,r.ty,plan.str(r.name),reason))))
        }
        if status==3 {
            let r=&plan.resources[out[1] as usize];
            return Err(err(super::without_carrier(plan,r.ty,plan.str(r.name),
                "The source still needs a carrier for runtime arguments or refresh")))
        }
        if status==4 {
            let r=&plan.mutations[out[1] as usize];
            return Err(err(super::without_carrier(plan,r.ty,plan.str(r.name),
                "An app mutation needs a runtime carrier")))
        }
        let reads=resource_steps(plan).map_err(|reason|Refusal::new("web.rust-bake-plan",reason).at(name))?;
        if status!=0 {return Err(Refusal::new("web.rust-bake-plan","Invalid plan view").at(name))}
        let known:Vec<bool>=out[2..].iter().map(|&x|x==1).collect();
        let mut store=Vec::new();
        let mut rows=Vec::new();
        let mut loans=Vec::new();
        for (row,flag) in plan.resources.iter().zip(&known) {
            let text=plan.str(row.source);
            loans.push((store.len() as u32,text));
            rows.extend([store.len() as u32,text.len() as u32,u32::from(*flag)]);
            store.extend(text.as_bytes());
            store.push(0); // distinct offsets even for empty names
        }
        for row in &plan.sources {
            let text=plan.str(row.name);
            rows.extend([store.len() as u32,text.len() as u32,row.ty.0]);
            store.extend(text.as_bytes());
        }
        let mut catalog=vec![0;3*known.len()];
        let n=k::web_data_catalog(&store,&rows,known.len() as u32,&mut catalog).unwrap();
        catalog.truncate(n.try_into().unwrap());
        // Reconstitute the exact public BTreeSet type from K's selected loans.
        let names=catalog.chunks_exact(3).map(|row|{
            let i=loans.binary_search_by_key(&row[0],|pair|pair.0).unwrap();
            loans[i].1
        }).collect();
        Ok(Self{plan,known,name,names,reads,store,catalog})
    }
