// One synchronous host request at a time. Each new instance owns its
// own state, file or child handle, and never shares a completion queue.
struct DataJob([u32;3]);
impl DataJob {
    fn new(first:u32)->Self {
        let mut job=Self([0;3]);
        assert_eq!(k::web_data_begin(1,first,&mut job.0).unwrap(),i64::from(first));
        job
    }
    fn operation(&self)->u32 {self.0[2]}
    fn complete(&mut self,ok:bool)->u32 {
        let [epoch,serial,operation]=self.0;
        k::web_data_complete(epoch,serial,operation,ok,false,&mut self.0).unwrap().try_into().unwrap()
    }
}
