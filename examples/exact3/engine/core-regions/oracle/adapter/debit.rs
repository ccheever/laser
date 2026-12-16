    fn outer(&mut self, bytes: usize, body: &[Step]) -> Result<(), Trap> {
        self.debit(bytes, body, true)
    }

    fn debit(&mut self, bytes: usize, body: &[Step], outer:bool) -> Result<(), Trap> {
        match regions_k::ffi::cr_debit(&mut self.state,bytes as u64,outer,self.keep.is_some()).unwrap() {
            0 => Err(Trap::ValueTooLarge { pc: body.last().map_or(0, |s| s.pc) }),
            1 => Ok(()),
            2 => self.keep.as_deref_mut().unwrap().charge_outer(self.p,bytes),
            _ => unreachable!(),
        }
    }
