// K owns sorted insertion and removal. Payloads do not cross the ABI.
// The key lane is private. Each move returned by K has one payload move.
#[derive(Debug,Default)]
pub(super) struct Tickets {
    keys: Vec<u64>,
    slots: Vec<Call<CapabilityInfo>>,
}
impl Tickets {
    pub(super) fn len(&self)->usize { self.slots.len() }
    pub(super) fn clear(&mut self) { self.slots.clear() }
    pub(super) fn values(&self)->impl Iterator<Item=&Call<CapabilityInfo>> { self.slots.iter() }
    pub(super) fn into_values(self)->impl Iterator<Item=Call<CapabilityInfo>> { self.slots.into_iter() }
    fn step(&mut self,ticket:Ticket,mode:u32)->(usize,bool) {
        loop {
            let n=self.slots.len().try_into().unwrap();
            match crate::k::ios_ticket(&mut self.keys,n,ticket,mode).unwrap(){
                -1=>self.keys.resize(self.keys.len().max(1)*2,0),
                v if v>=0=>return (v as u32 as usize,v>>32!=0),
                _=>panic!("invalid ticket storage")
            }
        }
    }
    pub(super) fn insert(&mut self,ticket:Ticket,call:Call<CapabilityInfo>){
        let (i,replace)=self.step(ticket,1);
        if replace {self.slots[i]=call} else {self.slots.insert(i,call)}
    }
    pub(super) fn get(&mut self,ticket:&Ticket)->Option<&Call<CapabilityInfo>>{
        let (i,present)=self.step(*ticket,0);
        present.then(||&self.slots[i])
    }
    pub(super) fn remove(&mut self,ticket:&Ticket)->Option<Call<CapabilityInfo>>{
        let (i,present)=self.step(*ticket,2);
        present.then(||self.slots.remove(i))
    }
}
