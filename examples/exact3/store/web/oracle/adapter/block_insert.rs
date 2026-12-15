let costs=costs();
let charge=k::sw_block_cost(bytes.len() as u64,&costs,false,cfg!(target_vendor="apple")).unwrap() as usize;
loop {
    let same=self.held.number(&place);
    match k::sw_block_room(bytes.len() as u64,charge as u64,costs[0],self.charged as u64,self.limit() as u64,same!=0,self.layouts!=0).unwrap(){
        0=>return,
        1=>self.remove(same,false),
        2=>{
            for held in self.held.values_mut(){
                if let Data::Pointers(record)=&mut held.data{
                    held.data=Data::Raw(std::mem::take(&mut record.bytes));
                }
            }
            self.event(3,0,false);
        }
        3=>{
            self.remove(self.held.state[0],true);
        }
        4=>break,
        _=>unreachable!()
    }
}
self.event(1,charge,false);
self.held.put(place,Held{tick:self.tick,data:Data::Raw(bytes.into())});
