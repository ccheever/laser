let charge=chunk(bytes.len())+ENTRY;
loop {
    let same=self.held.number(&place);
    match k::sw_block_room(bytes.len() as u64,charge as u64,ROOTS as u64,self.charged as u64,self.limit() as u64,same!=0,self.layouts!=0).unwrap(){
        0=>return,
        1=>self.remove(same),
        2=>{
            for held in self.held.values_mut(){
                if let Data::Pointers(record)=&mut held.data{
                    held.data=Data::Raw(std::mem::take(&mut record.bytes));
                }
            }
            self.charged-=self.layouts*CHECKED;
            self.layouts=0;
        }
        3=>{
            self.remove(self.held.state[0]);
            #[cfg(any(test,feature="observe"))]
            {self.changes[1]+=1;}
        }
        4=>break,
        _=>unreachable!()
    }
}
self.tick+=1;
self.held.put(place,Held{tick:self.tick,data:Data::Raw(bytes.into())});
self.charged+=charge;
#[cfg(any(test,feature="observe"))]
{
    self.peak=self.peak.max(self.charged+ROOTS);
    self.changes[0]+=1;
}
