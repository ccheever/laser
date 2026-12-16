    fn mutation(&mut self,index:usize,failed:bool,_pc:usize)->Result<Value,Trap>{
        Ok(self.state.mutation(index,u32::from(failed)))
    }

    fn mutation_failure(&mut self,index:usize,_pc:usize)->Result<Value,Trap>{
        Ok(self.state.mutation(index,2))
    }
