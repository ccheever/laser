    fn derive(&mut self, index:u32, pc:usize) -> Result<Value,Trap> {
        let row=self.plan.derives.get(index as usize).ok_or(Trap::Malformed{pc})?;
        let name=self.plan.str(row.name).as_bytes();
        let hit=cli_k::cli_assert_cache(0,index,name,&mut self.index).unwrap();
        if hit==u32::MAX {return Err(Trap::Malformed{pc})}
        if hit!=0 {return Ok(self.derive_cache[hit as usize-1].clone())}
        let steps=exact_core_eval::lower(self.plan.code(row.body)).map_err(|_|Trap::Malformed{pc})?;
        let value=exact_core_eval::run(&steps,self.plan,self)?;
        let id=cli_k::cli_assert_cache(1,index,name,&mut self.index).unwrap();
        assert_eq!(id as usize,self.derive_cache.len()+1);
        self.derive_cache.push(value.clone());
        Ok(value)
    }
