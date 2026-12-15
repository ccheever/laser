    fn occupied(&self)->bool { self.next(false).is_some() }
    fn next(&self,first:bool)->Option<SlotKind>{
        match ffi::pw_next(&self.queue,first).unwrap(){
            0=>Some(SlotKind::Open),1=>Some(SlotKind::Edit),2=>Some(SlotKind::Read),
            3=>Some(SlotKind::Install),4=>Some(SlotKind::Dismiss),5=>Some(SlotKind::Request),
            6=>None,_=>unreachable!()
        }
    }
    fn place(&mut self,kind:SlotKind,work:W)->Slot<W>{
        self.replace_slot(kind,Slot::Posted(work))
    }
    fn replace_slot(&mut self,kind:SlotKind,slot:Slot<W>)->Slot<W>{
        let value=match slot{ Slot::Free=>0,Slot::Posted(_)=>1,Slot::Taken=>2};
        ffi::pw_slot(&mut self.queue,kind as u32,value).unwrap();
        std::mem::replace(&mut self.slots[kind as usize],slot)
    }
    fn stop(&mut self)->([Slot<W>;SLOT_COUNT],usize){
        let n=ffi::pw_stop(&mut self.queue).unwrap();
        self.admitting=false;
        self.stop=true;
        (std::mem::replace(&mut self.slots,std::array::from_fn(|_|Slot::Free)),n as usize)
    }
    fn shutdown(&self,asynchronous:bool)->u32{
        ffi::pw_shutdown(self.ended,!matches!(self.close,Close::Idle),asynchronous).unwrap()
    }
