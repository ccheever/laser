    fn mutation(&mut self,index:usize,failed:bool,_pc:usize)->Result<Value,Trap>{
        let value=self.state.mutation_failures.get(index);
        let tag=snapshot_abi::snapshot::ce_snapshot_scope_mutation(u32::from(failed),
            self.state.pending_mutations.get(index)==Some(&true),value.is_some(),
            matches!(value,Some(Value::Option(None)))).unwrap();
        Ok(Value::Bool(tag==1))
    }

    fn mutation_failure(&mut self,index:usize,_pc:usize)->Result<Value,Trap>{
        let value=self.state.mutation_failures.get(index);
        Ok(match snapshot_abi::snapshot::ce_snapshot_scope_mutation(2,false,value.is_some(),matches!(value,Some(Value::Option(None)))).unwrap() {
            2=>Value::NONE,
            3=>value.unwrap().clone(),
            _=>unreachable!()
        })
    }

