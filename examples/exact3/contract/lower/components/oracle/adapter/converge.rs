        let names:Vec<_>=file.components.iter().map(|c|u32::from(keep.contains(&c.name))
            +2*u32::from(next_keep.contains(&c.name))).collect();
        let mut occurrences=Vec::new();
        for (name,list) in &contexts{
            for (sp,_) in list{
                occurrences.push(u32::from(body_sites.contains(&(*name,*sp)))
                    +2*u32::from(next_sites.contains(&((*name).to_owned(),*sp))));
            }
        }
        let full=&expanded.root;
        let status=cl_ffi::ffi::cl_components_converge(&names,&occurrences,allow_frames,errors.len() as u32,
            defs.len() as u32,full.states.len() as u32,ex.root.states.len() as u32,
            full.actions.len() as u32,ex.root.actions.len() as u32).unwrap();
        if status==1 {return None}
        if status==0 {
