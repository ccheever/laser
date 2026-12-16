use crate::fw;
struct Completed(Vec<u32>);
impl Completed {
    #[cfg(test)]
    fn len(&self) -> usize { self.0[1] as usize }
}
pub(super) struct Checker {
    worker: Option<Worker>,
    sent: Option<Job>,
    strings: Vec<Option<String>>,
    done: Completed,
}
impl Default for Checker {
    fn default()->Self {
        Self {worker:None,sent:None,strings:vec![],done:Completed(vec![0;327])}
    }
}
impl Checker {
    fn intern(&mut self, text:&str)->u32 {
        if let Some(i)=self.strings.iter().position(|x|x.as_deref()==Some(text)) {
            return i.try_into().unwrap();
        }
        let i=self.strings.iter().position(Option::is_none).unwrap_or(self.strings.len());
        if i==self.strings.len() { self.strings.push(None); }
        self.strings[i]=Some(text.into());
        i.try_into().unwrap()
    }
    fn step(&mut self, op:u32,key:&str,job:Option<&Job>)->u32 {
        let k=self.intern(key);
        let p=job.map_or(0,|j|self.intern(&j.print));
        // A job identity is compared only with the one remaining sent pin.
        let id=self.done.0[4] ^ u32::from(job!=self.sent.as_ref());
        let result=loop {
            let v=fw::cli_checker_step(&mut self.done.0,op,k,p,id).unwrap();
            assert_ne!(v,5);
            if v!=4 {break v;}
            self.done.0.resize(self.done.0.len().checked_add(128).unwrap(),0);
        };
        if self.done.0[3]==0 { self.sent=None; }
        else if id==self.done.0[4] && self.sent.as_ref()!=job { self.sent=job.cloned(); }
        let mut ids=vec![0;self.done.0.len()];
        let n=usize::try_from(fw::cli_fw_pins(&self.done.0,&mut ids).unwrap()).unwrap();
        for (i,v) in self.strings.iter_mut().enumerate() {
            if !ids[..n].contains(&(i as u32)){*v=None}
        }
        result
    }
    pub fn made(&mut self,key:&str) {assert_eq!(self.step(0,key,None),1);}
    pub fn poll(&mut self) {
        while let Some((_,rx))=&self.worker {
            match rx.try_recv() {
                Ok((j,outcome))=>{
                    let op=match outcome {Outcome::Lost=>6,Outcome::Built(true)=>7,Outcome::Built(false)=>8};
                    assert_eq!(self.step(op,&j.key,Some(&j)),1);
                }
                Err(TryRecvError::Empty)=>break,
                Err(TryRecvError::Disconnected)=>{
                    self.worker=None;
                    self.step(5,"",None);
                }
            }
        }
    }
    pub fn known(&mut self,key:&str,job:impl FnOnce()->Job)->bool {
        self.poll();
        match self.step(1,key,None) {
            1=>return true,
            2=>(),
            x=>panic!("job request {x}"),
        }
        let j=job();
        let request=self.step(2,&j.key,Some(&j));
        if request<=1 {return request==1}
        if request==6 {
            let (jobs,take)=channel();
            let (give,results)=channel();
            if std::thread::Builder::new().name("forma-check".into()).spawn(move||work(take,give)).is_ok(){
                self.worker=Some((jobs,results));
            }
        } else {assert_eq!(request,3)}
        let ok=self.worker.as_ref().is_some_and(|(tx,_)|tx.send(j.clone()).is_ok());
        if !ok { self.worker=None; }
        self.step(if ok {3}else{4},&j.key,Some(&j))==1
    }
    fn query(&self,op:u32,key:&str)->bool {
        let k=self.strings.iter().position(|x|x.as_deref()==Some(key)).map_or(u32::MAX,|n|n as u32);
        fw::cli_checker_step(&mut self.done.0.clone(),op,k,0,0).unwrap()==1
    }
    pub fn failed(&mut self,key:&str)->bool {self.poll();self.query(11,key)}
    pub fn seen_failed(&self,key:&str)->bool {self.query(11,key)}
    pub fn seen_passed(&self,key:&str)->bool {self.query(12,key)}
    #[cfg(test)]
    pub fn busy(&mut self)->bool {self.poll();self.query(10,"")}
}
