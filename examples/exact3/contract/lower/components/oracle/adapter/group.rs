        let mut contexts=use_contexts(&ex.root.view,&style_map,allow_frames);
        let root=contexts.len();
        if allow_frames {
            for c in called.iter().skip(1){
                if keep.contains(&c.name){contexts.extend(use_contexts(&c.view,&style_map,true));}
            }
        }
        let mut catalog=Occurrences::default();
        let mut pairs=Occurrences::default();
        for name in &keep {catalog.add(name.as_bytes());}
        for &(name,span,_) in &contexts {
            catalog.add(name.as_bytes());
            pairs.site(name,span);
        }
        let (ids,starts,order)=catalog.groups(keep.len());
        let (pair_ids,reps)=pairs.resolve(false);
        let mut body=vec![0;reps.len()];
        assert_eq!(cl_ffi::ffi::cl_components_mark(&pair_ids,root as u32,&mut body).unwrap(),0);
        let mut next_keep = BTreeSet::new();
        let mut next_sites = BTreeSet::new();
        let mut defs = BTreeMap::new();
        let mut site_contexts = BTreeMap::new();
        for (name,id) in keep.iter().zip(ids) {
            let id=id as usize;
            let all=&order[starts[id] as usize..starts[id+1] as usize];
            let has_a11y_tmpl=a11y_templates.contains_key(name);
