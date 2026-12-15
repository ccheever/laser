    fn post(&mut self,Posted::Origin(work):Posted<C>)->Option<Answer<C>>{
        let tag=work.op.kind() as u32;
        let slot=ffi::pw_kind(tag).unwrap() as usize;
        let rc=ffi::pw_place(&mut self.slots,tag).unwrap();
        assert_ne!(rc,2);
        let prior=self.payloads[slot].replace(work);
        match rc { 1=>Some(retired(prior.unwrap())),_=>None }
    }
    fn step(&mut self)->Served<Answer<C>>{
        let tag=ffi::pw_take(&mut self.slots,false).unwrap();
        if tag==5 {
            return match ffi::pw_idle(self.writer.maintain().unwrap_or(false)).unwrap(){
                2=>Served::Owed,4=>Served::Idle,_=>unreachable!()
            };
        }
        let slot=ffi::pw_kind(tag).unwrap() as usize;
        let CollectionWork{capability,op}=self.payloads[slot].take().unwrap();
        Served::Answered(Answer::Origin{capability,reply:self.writer.answer(op)})
    }
    fn unanswered(&self)->usize {ffi::pw_count(&self.slots).unwrap() as usize}
