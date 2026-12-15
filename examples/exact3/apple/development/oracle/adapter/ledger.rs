#[derive(Default)]
struct Ledger {
    slots:Vec<u64>,
    tickets:Vec<u64>,
    rows:Vec<Held>,
}
impl Ledger {
    fn slot(&mut self,key:u64,insert:bool)->Option<usize>{
        loop {
            let n=crate::ffi::dev_slot(&mut self.slots,key,insert,self.rows.len().try_into().unwrap()).unwrap();
            if n>=0{return (n as usize).checked_sub(1)}
            let mut grown=vec![0;(-n) as usize];
            assert!(crate::ffi::dev_rebuild(&self.tickets,&mut grown).unwrap());
            self.slots=grown;
        }
    }
    fn insert(&mut self,key:u64,held:Held){
        let i=self.slot(key,true).unwrap();
        if i==self.rows.len(){
            self.tickets.push(key);
            self.rows.push(held);
        }else{self.rows[i]=held}
    }
    fn get_mut(&mut self,key:&u64)->Option<&mut Held>{
        let i=self.slot(*key,false)?;
        self.rows.get_mut(i)
    }
    fn iter(&self)->impl Iterator<Item=(&u64,&Held)> {
        let mut order=vec![0;self.tickets.len()];
        assert!(crate::ffi::dev_order(&self.tickets,&mut order).unwrap());
        order.into_iter().map(move |i|(&self.tickets[i as usize],&self.rows[i as usize]))
    }
}
