#[derive(Default)]
struct Queue<T>{
    nodes:Vec<u64>,
    slots:Vec<u32>,
    payloads:Vec<Option<T>>,
    count:u32,
}
impl<T> Queue<T>{
    fn new()->Self{ Self{nodes:vec![],slots:vec![],payloads:vec![],count:0} }
    fn push(&mut self,node:u64,item:T){
        let slot=self.payloads.len().try_into().unwrap();
        self.nodes.push(0);
        self.slots.push(0);
        self.count=crate::ffi::and_events(&mut self.nodes,&mut self.slots,self.count,1,node,slot).unwrap();
        self.payloads.push(Some(item));
    }
    fn take(&mut self)->Vec<T>{
        let count=self.count as usize;
        self.count=crate::ffi::and_events(&mut self.nodes,&mut self.slots,self.count,0,0,0).unwrap();
        let moved=self.slots[..count].iter().map(|&i|self.payloads[i as usize].take().unwrap()).collect();
        self.nodes.clear();
        self.slots.clear();
        self.payloads.clear();
        moved
    }
    fn detach(&mut self,node:u64){
        self.count=crate::ffi::and_events(&mut self.nodes,&mut self.slots,self.count,2,node,0).unwrap();
        let mut live=Vec::with_capacity(self.count as usize);
        for (i,slot) in self.slots[..self.count as usize].iter_mut().enumerate() {
            live.push(self.payloads[*slot as usize].take());
            *slot=i as u32;
        }
        self.nodes.truncate(live.len());
        self.slots.truncate(live.len());
        self.payloads=live;
    }
}
