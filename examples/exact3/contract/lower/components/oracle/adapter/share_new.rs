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
        // One immutable native expansion per call. These local lease
        // IDs stay fixed until K publishes the insertion links.
        let mut classes=vec![0;thunks.len()];
        let mut state=[0;7];
        let (mut left,mut right,mut equal)=(u32::MAX,u32::MAX,false);
        loop {
            match cl_ffi::ffi::cl_sharing_equality(1,0,1,left,right,equal,
                &triples,&mut slots,&mut state,&mut prior,&mut classes).unwrap() {
                1=>{
                    left=state[4] as u32;
                    right=state[5] as u32;
                    equal=thunks[left as usize].expr==thunks[right as usize].expr;
                }
                3=>break,
                other=>panic!("invalid equality job {other}"),
            }
        }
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
