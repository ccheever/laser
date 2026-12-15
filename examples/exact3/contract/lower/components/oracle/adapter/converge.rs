        let names:Vec<_>=file.components.iter().map(|c|u32::from(keep.contains(&c.name))
            +2*u32::from(next_keep.contains(&c.name))).collect();
        let mut chosen=Occurrences::default();
        for (name,span) in &next_sites{chosen.site(name,*span);}
        for &(name,span,_) in &contexts{chosen.site(name,span);}
        let occurrences:Vec<_>=chosen.link(next_sites.len(),false).into_iter().zip(pair_ids)
            .map(|(key,pair)|body[pair as usize]+2*u32::from(key!=0)).collect();
        let full=&expanded.root;
        let status=cl_ffi::ffi::cl_components_converge(&names,&occurrences,allow_frames,errors.len() as u32,
            defs.len() as u32,full.states.len() as u32,ex.root.states.len() as u32,
            full.actions.len() as u32,ex.root.actions.len() as u32).unwrap();
        if status==1 {return None}
        if status==0 {
