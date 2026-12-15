    pub fn new(ex:&'a contract_syntax::Expanded)->Self {
        let thunks=&ex.thunks;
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
                if t.owner==other.owner && t.expr==other.expr {break}
                prior=r;
            }
        }
        #[cfg(test)]
        let max_bucket=table.chunks_exact(3).map(|b|b[2] as usize).max().unwrap_or(0);
        Self {
            keys,table,links,
            cache:vec![0;2*thunks.len()],
            stack:vec![0;4*MAX_SHARED_DEPTH+1],
            types:vec![None;thunks.len()],
            parents:ex.instances.iter().map(|i|i.parent.unwrap_or(u32::MAX)).collect(),
            thunks,
            svg_fold:SvgFold::default(),
