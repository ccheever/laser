        self.track(Opcode::LoadDerive as u32, index, pc)?;
        let state = self.state;
        let same = std::ptr::eq(self.plan,state.index.plan.as_ref());
        let row = self.plan.derives.get(index as usize);
        let find = row.and_then(|r| state.index.pk_finds.get(&(r.body.offset,r.body.len)));
        let (source,cache,h) = self.choose(index,same,find.is_some(),0,pc)?;
        let plan_cache = state.index.const_derives.get().unwrap();
        match source {
            0 => return Ok(self.frames.unwrap().0.values[h as usize - 1].clone()),
            1 => return Ok(plan_cache.borrow().items[h as usize - 1].clone()),
            2 => return Ok(state.roots.borrow()[h as usize - 1].clone()),
            3..=6 => {}
            _ => return Err(Trap::Malformed{pc}),
        }
        let mut inner = DevScope { plan:self.plan, state, frames:self.frames, extra:self.extra, inner:true };
        let value = if source == 3 {
            inner.job(row.unwrap().body,false,Some((index,pc))).map_err(|e| match e {
                EvalFailure::Run(t) => t,
                EvalFailure::Message(_) => Trap::Malformed{pc},
            })?
        } else {
            let steps = inner.derive_steps(index,pc,same)?;
            run(&steps,self.plan,&mut inner)?
        };
        let bad = || Trap::Malformed{pc};
        let h = match cache {
            1 => lend(&mut plan_cache.borrow_mut().items,value.clone()),
            2 => lend(&mut state.roots.borrow_mut(),value.clone()),
            _ => return Ok(value),
        }.map_err(|_|bad())?;
        let (_,target,completed) = self.choose(index,same,false,h,pc)?;
        let saved = match target {
            1 => plan_cache.borrow_mut().k.remember(0,index,completed),
            2 => state.k.borrow_mut().remember(0,index,completed),
            _ => return Err(bad()),
        };
        accepted(saved).map_err(|_|bad())?;
        Ok(value)
    }

