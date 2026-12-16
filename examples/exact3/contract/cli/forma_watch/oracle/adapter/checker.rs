use crate::fw;
struct Completed(Vec<u32>);
impl Completed {
    #[cfg(test)]
    fn len(&self) -> usize { self.0[1] as usize }
}
pub(super) struct Checker {
    worker: Option<Worker>,
    pool: fw::WatchPool,
    done: Completed,
}
impl Default for Checker {
    fn default()->Self {
        Self {worker:None,pool:Default::default(),done:Completed(vec![0;327])}
    }
}
impl Checker {
    fn step(&mut self, op:u32,key:&str,job:Option<&Job>)->u32 {
        // Borrowed structural encoding. Path components preserve Path equality
        // across redundant separators. No Rust copy survives the call.
        fn field(dst:&mut Vec<u8>,s:&[u8]){
            dst.extend_from_slice(&(s.len() as u64).to_le_bytes());
            dst.extend_from_slice(s);
        }
        fn path(dst:&mut Vec<u8>,p:&Path){
            for c in p.components() {field(dst,c.as_os_str().as_encoded_bytes())}
            field(dst,&[]);
        }
        let mut bytes=Vec::new();
        if let Some(j)=job {
            path(&mut bytes,&j.root);
            path(&mut bytes,&j.dir);
            field(&mut bytes,j.key.as_bytes());
            for paths in [&j.inputs,&j.manifests] {
                bytes.extend_from_slice(&(paths.len() as u64).to_le_bytes());
                for p in paths {path(&mut bytes,p)}
            }
            field(&mut bytes,j.print.as_bytes());
        }
        let pool=&mut self.pool;
        loop {
            let result=fw::cli_fw_session(&mut pool.head,&mut pool.rows,&mut pool.data,&mut pool.table,
                &mut self.done.0,op,key.as_bytes(),job.map_or(&[][..],|j|j.print.as_bytes()),&bytes).unwrap();
            if pool.retry(result) { continue }
            if result==4 {fw::grow(&mut self.done.0,u32::MAX as usize);continue}
            assert_ne!(result,5);
            return result.try_into().unwrap()
        }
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
        let pool=&self.pool;
        fw::cli_fw_read(pool.head,&pool.rows,&pool.data,&self.done.0,op,key.as_bytes()).unwrap()
    }
    pub fn failed(&mut self,key:&str)->bool {self.poll();self.query(11,key)}
    pub fn seen_failed(&self,key:&str)->bool {self.query(11,key)}
    pub fn seen_passed(&self,key:&str)->bool {self.query(12,key)}
    #[cfg(test)]
    pub fn busy(&mut self)->bool {self.poll();self.query(10,"")}
}
