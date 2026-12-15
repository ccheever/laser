#[cfg(test)]
impl<W> Slots<W>{
    fn queue_row(&self)->Vec<u64>{
        let mut row=vec![];
        for slot in &self.slots{
            row.push(match slot {Slot::Free=>0,Slot::Posted(_)=>1,Slot::Taken=>2});
        }
        for kind in self.waiting{row.push(kind.map_or(6,|v|v as u64));}
        row.push(self.next(true).map_or(6,|v|v as u64));
        row.push(self.next(false).map_or(6,|v|v as u64));
        row
    }
    fn place(&mut self,kind:SlotKind,work:W)->Slot<W>{
        let mut row=self.queue_row();
        row.extend([kind as u64,1]);
        let result=self.original_place(kind,work);
        row.extend(self.queue_row());
        crate::record("queue",&row);
        result
    }
    fn replace_slot(&mut self,kind:SlotKind,slot:Slot<W>)->Slot<W>{
        let mut row=self.queue_row();
        row.extend([kind as u64,match slot {Slot::Free=>0,Slot::Posted(_)=>1,Slot::Taken=>2}]);
        let result=self.original_replace_slot(kind,slot);
        if row[15]!=1{
            row.extend(self.queue_row());
            crate::record("queue",&row);
        }
        result
    }
}

#[test]
fn permutations(){
    let kinds=[SlotKind::Open,SlotKind::Edit,SlotKind::Read,SlotKind::Install,SlotKind::Dismiss,SlotKind::Request];
    for start in 0..6{
        let mut s=Slots{slots:std::array::from_fn(|_|Slot::Free),waiting:[None;6],
            admitting:true,stop:false,close:Close::Idle,ended:false,close_observers:None,
            close_waiters:0,seed:Default::default(),parks:vec![],answers:0,rests:0};
        for j in 0..6{ s.place(kinds[(j+start)%6],()); }
        s.place(SlotKind::Read,());
        for kind in kinds{
            s.replace_slot(kind,Slot::Taken);
            s.replace_slot(kind,Slot::Free);
        }
    }
}
