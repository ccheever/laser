        let depth=self.sharing.stack[0];
        let count=self.sharing.thunks.len() as u32;
        if cl_ffi::ffi::cl_sharing_owner(0,depth,count,0,false,false).unwrap()==0 {
            return Ok(None);
        }
        let mut cursor=[self.sharing.instance,0,0,0,0];
        let span=coords(e.span());
        #[cfg(test)]
        {
            let m=&mut self.sharing.meter;
            m.reads+=1;
            if m.global_bucket_seed {
                m.visits+=self.sharing.thunks.iter().filter(|t|t.expr.span()==e.span()).count();
            }
        }
        let mut seed=None;
        #[cfg(test)]
        if self.sharing.meter.wrong_sibling_seed {
            seed=self.sharing.thunks.iter().enumerate().find_map(|(i,t)|{
                (t.expr.span()==e.span() && t.instance!=self.sharing.instance
                    && self.sharing.cache[i*2]!=u32::MAX).then_some(i as u32+1)
            });
        }
        let found=loop {
            let seeded=seed.is_some();
            let s=&mut self.sharing;
            let next=seed.take().unwrap_or_else(||cl_ffi::ffi::cl_sharing(
                &s.keys,&s.svg_arm_owners.table,&s.links,&s.parents,&span,&s.cache,&mut cursor).unwrap());
            assert_ne!(next,u32::MAX);
            if next==0 {break None}
            let i=(next-1) as usize;
            let t=&s.thunks[i];
            let [kind,tag,arm]=s.svg_arm_owners.rows[i*3..i*3+3] else {unreachable!()};
            let (owner,own_scope)=match cl_ffi::ffi::cl_sharing_owner(1,depth,count,kind,seeded || t.expr==*e,false).unwrap(){
                0=>continue,
                2=>(None,s.root_scope.clone()),
                3=>{
                    let Some((id,inner))=self.arm_scopes.get(&(tag,arm as u8)) else {continue};
                    (Some(*id),inner.clone())
                },
                _=>unreachable!(),
            };
            if !seeded {
                // These two Plan tables grow by appending throughout the loan.
                let plan=self.b.plan();
                s.arm_regions.extend(plan.arms[s.arm_regions.len()..].iter().map(|a|a.region.0));
                s.region_parents.extend(plan.regions[s.region_parents.len()..].iter()
                    .map(|r|r.arm.map_or(u32::MAX, |a|a.0)));
                let distance=cl_ffi::ffi::cl_sharing_reach(&s.arm_regions,&s.region_parents,
                    s.arm.map_or(u32::MAX,|a|a.0),owner.map_or(u32::MAX,|a|a.0)).unwrap();
                assert_ne!(distance,u32::MAX);
                let reachable=distance!=0;
                if cl_ffi::ffi::cl_sharing_owner(2,depth,count,kind,true,reachable).unwrap()!=4{continue}
                let events=read_events(e,scope,&own_scope);
                if !cl_ffi::ffi::cl_sharing_reads(&events,scope.region_depth(),own_scope.region_depth()).unwrap(){continue}
            }
            break Some((i,owner,own_scope))
        };
        let s=&mut self.sharing;
        #[cfg(test)]
        {
            s.meter.probes+=cursor[3] as usize;
            s.meter.visits+=cursor[4] as usize;
            s.meter.max_depth=s.meter.max_depth.max(cursor[2] as usize);
        }
        let Some((i,owner,own_scope))=found else {return Ok(None)};
        let thunk=&s.thunks[i];
        let id=i as u32;
        let mut state=[s.arm.map_or(u32::MAX,|a|a.0),s.instance,0,0];
        let status=cl_ffi::ffi::cl_sharing_publish(1,0,0,id,
            owner.map_or(u32::MAX,|a|a.0),thunk.instance,u32::MAX,u32::MAX,u32::MAX,u32::MAX,
            &mut s.cache,&mut s.stack,&mut state,&mut s.receipts,&mut s.published).unwrap();
        match status {
            0=>return Ok(None),
            1=>return Ok(Some((DerivesId(state[2]),s.types[state[3] as usize].clone()))),
            3=>{},
            _=>panic!("unexpected sharing status {status}")
        }
        s.arm=(state[0]!=u32::MAX).then_some(ArmsId(state[0]));
        s.instance=state[1];
        let mut asm=Asm::new();
        let compiled=expr::compile(self,&mut asm,&thunk.expr,&own_scope,&mut 0)
            .and_then(|ty|self.ty_id(&ty).map(|t|(ty,t)));
        let mut receipt=[u32::MAX;4];
        let result=compiled.map(|(ty,t)|{
            let body=self.b.code(asm);
            let row=self.b.derive(&thunk.name,t,body);
            self.b.set_derive_unsettled(row,owner);
            let mut site=u32::MAX;
            if let Some(sites)=&mut self.sites {
                site=sites.derives.len() as u32;
                sites.derives.push(crate::sites::Declared{name:thunk.name.clone(),span:thunk.span,
                    instance:thunk.instance,component:None});
            }
            receipt=[row.0,self.sharing.types.len() as u32,body.offset,site];
            ty
        });
        let s=&mut self.sharing;
        let [derive,ty,body,site]=receipt;
        let rc=cl_ffi::ffi::cl_sharing_publish(1,0,if result.is_err(){2}else{1},id,0,0,
            derive,ty,body,site,&mut s.cache,&mut s.stack,&mut state,&mut s.receipts,&mut s.published).unwrap();
        assert_eq!(rc,u32::from(result.is_ok()));
        s.arm=(state[0]!=u32::MAX).then_some(ArmsId(state[0]));
        s.instance=state[1];
        s.types.push(result?);
        Ok(Some((DerivesId(state[2]),s.types[state[3] as usize].clone())))
    }
}

fn coords(s:Span)->[u32;4]{[s.source_id,s.line,s.col,s.end_col]}
