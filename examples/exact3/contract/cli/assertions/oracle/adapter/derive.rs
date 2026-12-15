    fn derive(&mut self, index:u32, pc:usize) -> Result<Value,Trap> {
        let row=self.plan.derives.get(index as usize).ok_or(Trap::Malformed{pc})?;
        let name=self.plan.str(row.name).as_bytes();
        let hit=cli_k::cli_assert_cache(0,index,name,&mut self.index).unwrap();
        if hit==u32::MAX {return Err(Trap::Malformed{pc})}
        if hit!=0 {return self.derive_cache.get(hit-1).ok_or(Trap::Malformed{pc})}
        let steps=exact_core_eval::lower(self.plan.code(row.body)).map_err(|_|Trap::Malformed{pc})?;
        let value=exact_core_eval::run(&steps,self.plan,self)?;
        let id=cli_k::cli_assert_cache(1,index,name,&mut self.index).unwrap();
        self.derive_cache.put(id-1,&value);
        Ok(value)
    }
