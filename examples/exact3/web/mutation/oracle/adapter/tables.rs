        let mut data=MutationCensus::default();
        data.word(7,reached.len() as u64);
        for id in reached {data.text(plan.str(plan.slots[*id as usize].name));}
        data.word(7,plan.resources.len() as u64);
        for r in plan.resources.iter(){data.text(plan.str(r.name));}
        data.word(7,plan.mutations.len() as u64);
        for m in plan.mutations.iter(){data.text(plan.str(m.name));}
        data.text(&exact_plan_observe::state_schema(plan)?);
        data.word(7,census.sites.len() as u64);
        for v in &census.sites {data.value(v);}
        let styles=data.rows.len().try_into().unwrap();
        data.word(8,census.styles.len() as u64);
        for (key,v) in &census.styles {data.word(9,*key as u64);data.text(v);}
        let mut boundary=[0];
        let mut quote=Vec::new();
        let mut sites=Vec::new();
        let tables=k::write(data.bytes.len()+data.rows.len()*6+128,|dst|{
            quote.resize(dst.len(),0);
            sites.resize(dst.len(),0);
            k::web_mutation_tables(&data.rows,&data.bytes,census.edit_only as u8,styles,
                &mut boundary,&mut quote,&mut sites,dst)
        })?;
        let start=js.len()+boundary[0] as usize;
        js.push_str(&tables);
        if census.edit_scripts.is_some() {edit_tables=Some(start..js.len());}
