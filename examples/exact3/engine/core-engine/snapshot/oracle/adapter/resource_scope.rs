    fn resource(&mut self, index: u32, part: ResourcePart, _pc: usize) -> Result<Value,Trap> {
        let i=index as usize;
        let value=self.state.resources.get(i).and_then(Option::as_ref);
        let tail=self.state.tail.get(&i);
        let result=snapshot_abi::snapshot::ce_snapshot_scope_resource(part as u32,value.is_some(),
            self.state.pending_resources.get(i)==Some(&true),
            self.state.failed_resources.get(i).is_some_and(Option::is_some),
            self.state.current_resources.get(i)==Some(&true),tail.is_some()).unwrap();
        if let Some(reads)=&mut self.tracked_reads {
            reads.push((Opcode::from_wire((result>>32) as u8).unwrap(),index as u64));
        }
        Ok(match result as u32 {
            0=>Value::Unit,
            1=>Value::Bool(false),
            2=>Value::Bool(true),
            3=>Value::NONE,
            4=>value.unwrap().clone(),
            tag=>tail.unwrap()[tag as usize-5].clone()
        })
    }

