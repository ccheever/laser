    pub fn new(ex:&'a contract_syntax::Expanded)->Self {
        let thunks=&ex.thunks;
        let owners:Vec<_>=thunks.iter().map(|t|&t.owner).chain(ex.owners.iter()).flat_map(|item|match *item{
            Owner::Root=>[0,0,0],Owner::Instance=>[1,0,0],
            Owner::Arm{tag,arm}=>[2,tag,arm as u32]
        }).collect();
        let mut keys=Vec::new();
        let mut table=vec![0;3*(2*thunks.len()+1)];
        let mut links=vec![0;thunks.len()];
        for (id,t) in thunks.iter().enumerate(){
            keys.push(t.instance);
            keys.extend(coords(t.expr.span()));
            let mut prior=0;
            loop {
                let r=cl_ffi::ffi::cl_sharing_new(&keys,&mut table,&mut links,id as u32,prior).unwrap();
                assert_ne!(r,u32::MAX);
                if r==0 {break}
                let other=&thunks[(r-1) as usize];
                if cl_ffi::ffi::cl_sharing_alias(&owners,id as u32,r-1,t.expr==other.expr).unwrap() {break}
                prior=r;
            }
        }
        let mut registry=vec![0;1+owners.len()/3];
        let used=cl_ffi::ffi::cl_sharing_registry(&owners,&table,&mut vec![0;owners.len()/3],&mut registry).unwrap() as usize;
        assert!(used<=registry.len());
        #[cfg(test)]
        let max_bucket=registry[0] as usize;
        Self {
            keys,table,links,
            cache:vec![0;2*thunks.len()],
            stack:vec![0;4*MAX_SHARED_DEPTH+1],
            types:Vec::new(),receipts:vec![0;thunks.len()],owners,
            parents:ex.instances.iter().map(|i|i.parent.unwrap_or(u32::MAX)).collect(),
            thunks,
            svg_fold:SvgFold::default(),
