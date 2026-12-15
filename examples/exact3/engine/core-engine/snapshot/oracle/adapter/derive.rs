        // Loan one column at the requested index. The K selector sees
        // row zero in each of the slices and returns the cache to fill.
        let component=self.component_arg_val(index).cloned();
        let idx=index as usize;
        let plan_index=&self.state.index;
        let same=std::ptr::eq(self.plan,plan_index.plan.as_ref());
        let row=self.plan.derives.get(idx);
        let owned=row.is_some_and(|d|d.owner.is_some());
        let constant=plan_index.is_const_derive.get(idx).copied().unwrap_or(false);
        let find=row.and_then(|d|plan_index.pk_finds.get(&(d.body.offset,d.body.len)));
        let compiled=plan_index.derives.get(idx).and_then(Option::as_ref);
        let extra=self.extra_derives.get(&index).cloned();
        let cached=plan_index.const_derives.borrow().get(idx).and_then(Clone::clone);
        let root=self.state.cached_derives.borrow().get(idx).and_then(Clone::clone);
        let choose=|probe:bool,completed:u32| {
            let mut result=[0;2];
            let source=snapshot_abi::snapshot::ce_snapshot_derive_source(
                same,owned,constant,probe,0,component.is_some() as u32,
                &[compiled.is_some() as u32][..row.is_some() as usize],&[extra.is_some() as u32],
                &mut [cached.is_some() as u32],&mut [root.is_some() as u32],completed,&mut result).unwrap();
            (source,result[0])
        };
        let mut source=choose(find.is_some(),0).0;
        let mut value=None;
        if source==3 {
            value=self.state.eval_pk_find(self.plan,find.unwrap(),self.frames);
            if value.is_none(){source=choose(false,0).0;}
        }
        let value=if let Some(found)=value {found} else {
            let steps=match source {
                0=>return Ok(component.clone().unwrap()),
                1=>return Ok(cached.clone().unwrap()),
                2=>return Ok(root.clone().unwrap()),
                4=>compiled.unwrap().clone(),
                5=>extra.clone().unwrap(),
                6=>{
                    let lowered=index::lower(self.plan.code(row.unwrap().body)).map_err(|_|Trap::Malformed{pc})?;
                    self.extra_derives.insert(index,lowered.clone());
                    lowered
                }
                _=>return Err(Trap::Malformed{pc}),
            };
            let mut inner=DevScope {
                plan:self.plan,state:self.state,frames:self.frames,
                extra_derives:self.extra_derives,tracked_reads:None,
            };
            run(&steps,self.plan,&mut inner)?
        };
        match choose(false,2).1 {
            1=>plan_index.const_derives.borrow_mut()[idx]=Some(value.clone()),
            2=>self.state.cached_derives.borrow_mut()[idx]=Some(value.clone()),
            _=>{}
        }
        Ok(value)
    }

