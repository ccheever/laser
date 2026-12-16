    pub fn new(ex:&'a contract_syntax::Expanded)->Self {
        let thunks=&ex.thunks;
        let owners:Vec<_>=thunks.iter().map(|t|&t.owner).chain(ex.owners.iter()).flat_map(|item|match *item{
            Owner::Root=>[0,0,0],Owner::Instance=>[1,0,0],
            Owner::Arm{tag,arm}=>[2,tag,arm as u32]
        }).collect();
        let mut keys=Vec::new();
        let mut table=vec![0;3*(2*thunks.len()+1)];
        let mut links=vec![0;thunks.len()];
        let mut spans=crate::components::Occurrences::default();
        let mut names=crate::components::Occurrences::default();
        for (t,owner) in thunks.iter().zip(owners.chunks_exact(3)){
            keys.push(t.instance);
            keys.extend(coords(t.expr.span()));
            spans.span(t.expr.span());
            names.add(&owner.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>());
        }
        let spans=spans.resolve(false).0;
        let names=names.resolve(false).0;
        let triples:Vec<_>=thunks.iter().enumerate().flat_map(|(i,t)|[t.instance,spans[i],names[i]]).collect();
        let mut prior=vec![0;thunks.len()];
        let mut slots=vec![0;4*thunks.len()];
        assert_eq!(cl_ffi::ffi::cl_sharing_thunks(0,&triples,&[],&mut slots,&mut prior).unwrap(),0);
        // Syntax owns structural equality. Only compare candidates
        // requested by the owner's instance and span chain.
        let mut classes=Vec::with_capacity(thunks.len());
        for (i,t) in thunks.iter().enumerate(){
            let mut link=prior[i];
            let mut class=i as u32;
            while link!=0 {
                let j=(link-1) as usize;
                if t.expr==thunks[j].expr { class=classes[j]; break; }
                link=prior[j];
            }
            classes.push(class);
        }
        assert_eq!(cl_ffi::ffi::cl_sharing_thunks(0,&triples,&classes,&mut slots,&mut prior).unwrap(),0);
        for (i,&link) in prior.iter().enumerate(){
            if link==u32::MAX {continue}
            assert_eq!(cl_ffi::ffi::cl_sharing_new(&keys,&mut table,&mut links,i as u32,link).unwrap(),0);
        }
        let mut registry=vec![0;1+owners.len()/3];
        let used=cl_ffi::ffi::cl_sharing_registry(&owners,&table,&mut vec![0;owners.len()/3],&mut registry).unwrap() as usize;
        assert!(used<=registry.len());
        #[cfg(test)]
        let max_bucket=registry[0] as usize;
        Self {
            keys,links,
            cache:vec![0;2*thunks.len()],
            stack:vec![0;4*MAX_SHARED_DEPTH+1],
            types:Vec::new(),receipts:vec![0;thunks.len()],
            published:vec![0;6*thunks.len()],arm_regions:Vec::new(),region_parents:Vec::new(),
            parents:ex.instances.iter().map(|i|i.parent.unwrap_or(u32::MAX)).collect(),
            thunks,
            svg_fold:SvgFold::default(),
