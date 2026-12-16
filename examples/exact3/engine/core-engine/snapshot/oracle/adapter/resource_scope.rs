    fn resource(&mut self, index: u32, part: ResourcePart, pc: usize) -> Result<Value,Trap> {
        let (op, value) = self.state.resource(index, part as u32);
        self.track(op, index, pc)?;
        value.cloned().ok_or(Trap::Malformed{pc})
    }

    fn resource_failure(&mut self, index: usize, pc: usize) -> Result<Value,Trap> {
        self.state.resource(index.try_into().unwrap_or(u32::MAX),11).1
            .cloned().ok_or(Trap::Malformed{pc})
    }
